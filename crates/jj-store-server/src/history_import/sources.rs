//! Bounded native metadata discovery. No transcript bodies are returned from here.
use jj_store_capture::{CaptureResult, cursor_binding, profile::CaptureProfile};
use jj_store_service::capture_management::HistoryHarness;
use lapis_ai_capture::{
    SourceProfile,
    discovery::{ApprovedCodexRoot, CodexDirectoryScanner, CodexSourceCandidate},
    sessions::{OpenCodeDatabase, SessionMetadata},
    source_file,
};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    io::{ErrorKind, Read},
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

const MAX_SOURCES: usize = 1024;
const MAX_ENTRIES: usize = 4096;

#[derive(Clone)]
pub(super) enum Source {
    Codex(CodexSourceCandidate),
    Cursor {
        file: CodexSourceCandidate,
        root: PathBuf,
    },
    OpenCode {
        file: PathBuf,
        identity: (u64, u64),
        session: String,
    },
}

pub(super) struct Metadata {
    pub directory: PathBuf,
    pub session: String,
    pub updated: Option<i64>,
    pub binding: [u8; 32],
}

impl Source {
    pub fn physical(&self) -> (u64, u64) {
        match self {
            Self::Codex(candidate)
            | Self::Cursor {
                file: candidate, ..
            } => {
                let identity = candidate.identity();
                (identity.device, identity.inode)
            }
            Self::OpenCode { identity, .. } => *identity,
        }
    }

    pub fn metadata(&self, home: &Path) -> CaptureResult<Metadata> {
        match self {
            Self::Codex(file) => {
                if !file.revalidate()? {
                    return Err("source changed".into());
                }
                let (_, header, _) = source_file::inspect_codex(
                    SourceProfile::CodexCliJsonlV1,
                    file.path(),
                    Some(file.identity()),
                )?;
                let binding = Sha256::digest(&header.bytes).into();
                Ok(Metadata {
                    directory: header.directory,
                    session: header.session,
                    updated: modified(file.path()),
                    binding,
                })
            }
            Self::Cursor { file, root } => {
                if !file.revalidate()? {
                    return Err("source changed".into());
                }
                let session = file
                    .path()
                    .file_stem()
                    .and_then(|value| value.to_str())
                    .filter(|value| source_file::uuid_label(value))
                    .ok_or("unsupported Cursor session")?;
                let directory = cursor_directory(file.path(), root, home, session)?;
                let binding = Sha256::digest(directory.as_os_str().as_encoded_bytes()).into();
                Ok(Metadata {
                    directory,
                    session: session.to_owned(),
                    updated: modified(file.path()),
                    binding,
                })
            }
            Self::OpenCode {
                file,
                identity,
                session,
            } => {
                check_database(file, *identity)?;
                let row = OpenCodeDatabase::open(file)?.snapshot(session)?.metadata;
                check_database(file, *identity)?;
                Ok(database_metadata(row))
            }
        }
    }
}

fn modified(path: &Path) -> Option<i64> {
    let modified = std::fs::metadata(path).ok()?.modified().ok()?;
    i64::try_from(modified.duration_since(UNIX_EPOCH).ok()?.as_millis()).ok()
}

pub(super) fn check_database(path: &Path, expected: (u64, u64)) -> CaptureResult<()> {
    let (_, stamp) = source_file::open_regular(path, None)?;
    if (stamp.device, stamp.inode) != expected {
        return Err("OpenCode database changed".into());
    }
    Ok(())
}

pub(super) fn database_metadata(row: SessionMetadata) -> Metadata {
    let mut hash = Sha256::new();
    hash.update((row.version.len() as u64).to_be_bytes());
    hash.update(row.version.as_bytes());
    hash.update(row.directory.as_os_str().as_encoded_bytes());
    Metadata {
        directory: row.directory,
        session: row.id,
        updated: Some(row.updated_at),
        binding: hash.finalize().into(),
    }
}

pub(super) fn cursor_key(path: &Path) -> String {
    path.to_string_lossy()
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_owned()
}

fn cursor_workspaces(home: &Path) -> CaptureResult<HashMap<String, HashSet<PathBuf>>> {
    let root = home.join("Library/Application Support/Cursor/User/workspaceStorage");
    let entries = match std::fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(HashMap::new()),
        Err(error) => return Err(error.into()),
    };
    let mut workspaces: HashMap<String, HashSet<PathBuf>> = HashMap::new();
    for (index, entry) in entries.enumerate() {
        if index >= MAX_ENTRIES {
            return Err("Cursor workspace metadata exceeds discovery limits".into());
        }
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let Some(path) = workspace_folder(&entry.path().join("workspace.json"))? else {
            continue;
        };
        workspaces
            .entry(cursor_key(&path))
            .or_default()
            .insert(path);
    }
    Ok(workspaces)
}

fn workspace_folder(path: &Path) -> CaptureResult<Option<PathBuf>> {
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    const MAX_BYTES: u64 = 16 * 1024;
    if !metadata.is_file() || metadata.len() > MAX_BYTES {
        return Ok(None);
    }
    let (mut file, stamp) = source_file::open_regular(path, None)?;
    let mut bytes = Vec::new();
    (&mut file).take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_BYTES || !source_file::unchanged(&file, path, &stamp)? {
        return Err("Cursor workspace metadata changed".into());
    }
    Ok(serde_json::from_slice::<serde_json::Value>(&bytes)
        .ok()
        .and_then(|value| url::Url::parse(value["folder"].as_str()?).ok())
        .and_then(|url| url.to_file_path().ok()))
}

fn cursor_directory(
    path: &Path,
    root: &Path,
    home: &Path,
    session: &str,
) -> CaptureResult<PathBuf> {
    let relative = path.strip_prefix(root)?;
    let mut parts = relative.iter();
    let project = parts
        .next()
        .and_then(|part| part.to_str())
        .ok_or("Cursor project unavailable")?;
    if parts.next().and_then(|part| part.to_str()) != Some("agent-transcripts") {
        return Err("Cursor transcript outside project layout".into());
    }
    let workspaces = cursor_workspaces(home)?;
    let native = workspaces.get(project);
    if native.is_some_and(|paths| paths.len() != 1) {
        return Err("ambiguous Cursor workspace".into());
    }
    let folder = native.and_then(|paths| paths.iter().next());
    if path
        .with_extension("jj-store.json")
        .symlink_metadata()
        .is_ok()
    {
        let hint = [
            CaptureProfile::CursorDesktopTranscriptV1,
            CaptureProfile::CursorCliTranscriptV1,
        ]
        .into_iter()
        .find_map(|profile| cursor_binding::read(profile, path).ok())
        .ok_or("Cursor binding unavailable")?;
        if hint.session != session || folder.is_some_and(|folder| folder != &hint.directory) {
            return Err("conflicting Cursor workspace evidence".into());
        }
        return Ok(hint.directory);
    }
    folder
        .cloned()
        .ok_or_else(|| "Cursor workspace evidence unavailable".into())
}

pub(super) fn discover(
    harness: HistoryHarness,
    home: &Path,
    codex_home: Option<&Path>,
) -> CaptureResult<(Vec<Source>, bool)> {
    if harness == HistoryHarness::OpenCode {
        return discover_database(home);
    }
    let root_path = match harness {
        HistoryHarness::Codex => codex_home
            .map_or_else(|| home.join(".codex"), Path::to_owned)
            .join("sessions"),
        _ => home.join(".cursor/projects"),
    };
    let Some(root) = ApprovedCodexRoot::open(&root_path)? else {
        return Ok((vec![], false));
    };
    let mut scanner = if harness == HistoryHarness::Codex {
        CodexDirectoryScanner::new(root)?
    } else {
        CodexDirectoryScanner::cursor(root)?
    };
    let mut examined = 0;
    let mut sources = Vec::new();
    loop {
        let page = scanner.step(128, 16)?;
        examined += page.entries_examined;
        if page.unavailable_entries > 0 {
            return Err("history source scan unavailable".into());
        }
        for file in page.candidates {
            sources.push(if harness == HistoryHarness::Codex {
                Source::Codex(file)
            } else {
                Source::Cursor {
                    file,
                    root: root_path.clone(),
                }
            });
        }
        if page.complete || examined >= MAX_ENTRIES || sources.len() >= MAX_SOURCES {
            let limited = !page.complete || page.depth_limited > 0 || sources.len() > MAX_SOURCES;
            sources.truncate(MAX_SOURCES);
            return Ok((sources, limited));
        }
    }
}

fn discover_database(home: &Path) -> CaptureResult<(Vec<Source>, bool)> {
    let file = home.join(".local/share/opencode/opencode.db");
    match file.symlink_metadata() {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok((vec![], false)),
        result => result?,
    };
    let (_, stamp) = source_file::open_regular(&file, None)?;
    let identity = (stamp.device, stamp.inode);
    let database = OpenCodeDatabase::open(&file)?;
    let mut after = String::new();
    let mut sources = Vec::new();
    while sources.len() < MAX_SOURCES {
        let rows = database.sessions(&after, 64)?;
        if rows.is_empty() {
            return Ok((sources, false));
        }
        for row in rows {
            after.clone_from(&row.id);
            sources.push(Source::OpenCode {
                file: file.clone(),
                identity,
                session: row.id,
            });
        }
    }
    Ok((sources, !database.sessions(&after, 1)?.is_empty()))
}
