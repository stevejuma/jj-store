//! Read and sanitize an exact local snapshot inside the native service.
use super::sources::{Source, check_database, database_metadata};
use jj_store_capture::{CaptureResult, transcript_sanitization::TranscriptSanitizer};
use jj_store_service::capture_management::{HistoryEntry, HistoryEntryKind as Kind};
use lapis_ai_capture::sessions::{JsonlSnapshot, OpenCodeDatabase};
use serde_json::Value;
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

pub(super) const MAX_SOURCE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_ENTRIES: usize = 256;
const MAX_TEXT_BYTES: usize = 64 * 1024;
const MAX_PREVIEW_BYTES: usize = 2 * 1024 * 1024;
const OMISSION: &str = "Some source content was omitted.";

pub(super) struct Preview {
    pub digest: [u8; 32],
    pub directories: BTreeSet<PathBuf>,
    pub entries: Vec<HistoryEntry>,
}

pub(super) fn read(
    source: &Source,
    home: &Path,
    privacy: &TranscriptSanitizer,
    check: &dyn Fn() -> CaptureResult<()>,
) -> CaptureResult<Preview> {
    let metadata = source.metadata(home)?;
    if !source_directory(&metadata.directory) {
        return Err("invalid history workspace".into());
    }
    let mut directories = BTreeSet::from([metadata.directory.clone()]);
    let mut entries = Entries::new(privacy);
    let digest = match source {
        Source::Codex(candidate)
        | Source::Cursor {
            file: candidate, ..
        } => {
            let mut snapshot = JsonlSnapshot::open(candidate.clone(), MAX_SOURCE_BYTES)?;
            let mut first = true;
            loop {
                let page = snapshot.next(32, check)?;
                for value in page.records {
                    check()?;
                    if matches!(source, Source::Codex(_)) {
                        if value["type"] == "session_meta" {
                            if !first || value["payload"]["id"] != metadata.session {
                                return Err("Codex session binding changed".into());
                            }
                        } else if value["type"] == "turn_context" {
                            let directory = value["payload"]["cwd"]
                                .as_str()
                                .map(PathBuf::from)
                                .filter(|path| source_directory(path))
                                .ok_or("Codex turn directory unavailable")?;
                            directories.insert(directory);
                            if directories.len() > 32 {
                                return Err("history directory limit".into());
                            }
                        }
                        entries.codex(&value)?;
                    } else {
                        entries.parts(value["role"].as_str(), &value["message"]["content"])?;
                    }
                    first = false;
                }
                if page.complete {
                    break page.sha256;
                }
            }
        }
        Source::OpenCode {
            file,
            identity,
            session,
        } => {
            let mut snapshot = OpenCodeDatabase::open(file)?.snapshot(session)?;
            if database_metadata(snapshot.metadata.clone()).binding != metadata.binding {
                return Err("OpenCode workspace changed".into());
            }
            loop {
                let page = snapshot.next(16, check)?;
                for value in page.messages {
                    check()?;
                    if let Some(cwd) = value["info"]["path"].get("cwd") {
                        let directory = cwd
                            .as_str()
                            .map(PathBuf::from)
                            .filter(|path| source_directory(path))
                            .ok_or("OpenCode message directory unavailable")?;
                        directories.insert(directory);
                        if directories.len() > 32 {
                            return Err("history directory limit".into());
                        }
                    }
                    entries.parts(value["info"]["role"].as_str(), &value["parts"])?;
                }
                if page.complete {
                    check_database(file, *identity)?;
                    break page.sha256;
                }
            }
        }
    };
    let current = source.metadata(home)?;
    if current.session != metadata.session || current.binding != metadata.binding {
        return Err("history source binding changed".into());
    }
    check()?;
    if entries.values.is_empty() {
        return Err("no supported history content".into());
    }
    Ok(Preview {
        digest,
        directories,
        entries: entries.values,
    })
}

fn source_directory(path: &Path) -> bool {
    path.is_absolute()
        && path.parent().is_some()
        && path
            .to_str()
            .is_some_and(|p| p.len() <= 4096 && !p.chars().any(char::is_control))
        && !path.components().any(|c| {
            matches!(
                c,
                std::path::Component::ParentDir | std::path::Component::CurDir
            )
        })
}

struct Entries<'a> {
    values: Vec<HistoryEntry>,
    privacy: &'a TranscriptSanitizer,
    bytes: usize,
}

impl<'a> Entries<'a> {
    fn new(privacy: &'a TranscriptSanitizer) -> Self {
        Self {
            values: vec![],
            privacy,
            bytes: 0,
        }
    }

    fn codex(&mut self, record: &Value) -> CaptureResult<()> {
        if record["type"] != "response_item" {
            return Ok(());
        }
        let payload = &record["payload"];
        match payload["type"].as_str() {
            Some("message") => self.parts(payload["role"].as_str(), &payload["content"]),
            Some("function_call" | "custom_tool_call") => self.tool(
                payload["name"].as_str().unwrap_or("Tool call"),
                payload.get("arguments").or_else(|| payload.get("input")),
            ),
            Some("function_call_output" | "custom_tool_call_output") => {
                self.tool("Tool output", payload.get("output"))
            }
            _ => Ok(()),
        }
    }

    fn parts(&mut self, role: Option<&str>, parts: &Value) -> CaptureResult<()> {
        let kind = match role {
            Some("user") => Kind::User,
            Some("assistant") => Kind::Assistant,
            _ => return Ok(()),
        };
        let Some(parts) = parts.as_array() else {
            return self.push(Kind::Omission, OMISSION.to_owned());
        };
        for part in parts {
            match part["type"].as_str() {
                Some("input_text" | "output_text" | "text") => {
                    if let Some(text) = part["text"].as_str() {
                        self.push(kind, text.to_owned())?;
                    }
                }
                Some("tool_use") => self.tool(
                    part["name"].as_str().unwrap_or("Tool call"),
                    part.get("input"),
                )?,
                Some("tool_result") => self.tool("Tool output", part.get("content"))?,
                Some("tool") => {
                    let details = serde_json::json!({
                        "input": part["state"]["input"],
                        "output": part["state"]["output"],
                    });
                    self.tool(part["tool"].as_str().unwrap_or("Tool"), Some(&details))?;
                }
                Some("reasoning" | "thinking" | "step-start" | "step-finish") => {}
                _ => self.push(Kind::Omission, OMISSION.to_owned())?,
            }
        }
        Ok(())
    }

    fn tool(&mut self, label: &str, details: Option<&Value>) -> CaptureResult<()> {
        let text = details.map_or_else(
            || label.to_owned(),
            |details| {
                format!(
                    "{label}\n{}",
                    details
                        .as_str()
                        .map_or_else(|| details.to_string(), str::to_owned)
                )
            },
        );
        self.push(Kind::Tool, text)
    }

    fn push(&mut self, kind: Kind, text: String) -> CaptureResult<()> {
        if text.is_empty() {
            return Ok(());
        }
        if text.len() > MAX_TEXT_BYTES || self.values.len() >= MAX_ENTRIES {
            return Err("history exceeds the preview limit".into());
        }
        let redacted = self
            .privacy
            .sanitize(Value::String(text))
            .and_then(|payload| serde_json::from_slice::<String>(payload.bytes()).ok());
        let (kind, text) =
            redacted.map_or((Kind::Omission, OMISSION.to_owned()), |text| (kind, text));
        self.bytes += text.len();
        if self.bytes > MAX_PREVIEW_BYTES || text.len() > MAX_TEXT_BYTES {
            return Err("history exceeds the preview limit".into());
        }
        self.values.push(HistoryEntry { kind, text });
        Ok(())
    }
}

/// Parse an already bounded upload. Client metadata is never used as a path.
pub(super) fn read_upload(
    file: std::fs::File,
    harness: jj_store_service::capture_management::HistoryHarness,
    privacy: &TranscriptSanitizer,
    canceled: &std::sync::atomic::AtomicBool,
) -> CaptureResult<([u8; 32], Vec<HistoryEntry>)> {
    use jj_store_service::capture_management::{
        HistoryHarness as Harness, OPENCODE_HISTORY_EXPORT,
    };
    use sha2::{Digest, Sha256};
    use std::io::{BufRead as _, Read as _};

    const MAX_RECORD: u64 = 4 * 1024 * 1024;
    let mut input = std::io::BufReader::new(file);
    let mut entries = Entries::new(privacy);
    let mut line = Vec::new();
    let mut hash = Sha256::new();
    let mut first = true;
    loop {
        if canceled.load(std::sync::atomic::Ordering::Acquire) {
            return Err("preview canceled".into());
        }
        line.clear();
        if input
            .by_ref()
            .take(MAX_RECORD + 1)
            .read_until(b'\n', &mut line)?
            == 0
        {
            break;
        }
        if line.len() as u64 > MAX_RECORD || !line.ends_with(b"\n") {
            return Err("invalid or incomplete history record".into());
        }
        hash.update(&line);
        let record: Value = serde_json::from_slice(&line)?;
        if !record.is_object() {
            return Err("invalid history record".into());
        }
        match harness {
            Harness::Codex if first => {
                if record["type"] != "session_meta"
                    || record["payload"]["id"].as_str().is_none_or(str::is_empty)
                {
                    return Err("invalid Codex session header".into());
                }
            }
            Harness::Codex => {
                if record["type"] == "session_meta" {
                    return Err("multiple Codex sessions".into());
                }
                entries.codex(&record)?;
            }
            Harness::Cursor => {
                if !matches!(record["role"].as_str(), Some("user" | "assistant"))
                    || !record["message"]["content"].is_array()
                {
                    return Err("invalid Cursor transcript record".into());
                }
                entries.parts(record["role"].as_str(), &record["message"]["content"])?;
            }
            Harness::OpenCode if first => {
                if record != serde_json::json!({"format": OPENCODE_HISTORY_EXPORT}) {
                    return Err("invalid OpenCode export header".into());
                }
            }
            Harness::OpenCode => {
                if !matches!(record["role"].as_str(), Some("user" | "assistant"))
                    || !record["parts"].is_array()
                {
                    return Err("invalid OpenCode export record".into());
                }
                entries.parts(record["role"].as_str(), &record["parts"])?;
            }
        }
        first = false;
    }
    if entries.values.is_empty() {
        return Err("no supported history content".into());
    }
    Ok((hash.finalize().into(), entries.values))
}
