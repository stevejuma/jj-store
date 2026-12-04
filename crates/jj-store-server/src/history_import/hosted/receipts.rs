use super::*;
use crate::capture_journal_files::{self as files, Gate, Layout, Root, Stamp};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub(super) const MAX_REQUESTS: usize = 1024;
const LAYOUT: Layout = Layout {
    lock: "hosted-history.lock",
    temporary: ".hosted-history-",
    max_bytes: 32 * 1024 * 1024,
};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Snapshot {
    pub repository: RepositoryId,
    pub session: String,
    pub pending: Option<AgentDeltaRequest>,
}

impl Snapshot {
    pub fn status(&self, request_id: RequestId, complete: bool) -> HistoryImportStatus {
        HistoryImportStatus {
            request_id,
            repository: self.repository,
            phase: if complete {
                HistoryImportPhase::Completed
            } else {
                HistoryImportPhase::Accepted
            },
            session: complete.then(|| self.session.clone()),
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Intent {
    pub preview: String,
    pub snapshot: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Journal {
    version: u8,
    installation: String,
    pub requests: BTreeMap<String, Intent>,
    pub snapshots: BTreeMap<String, Snapshot>,
}

pub(super) struct Selected {
    root: Root,
    gate: Gate,
    stamp: Option<Stamp>,
    journal: Journal,
}

impl std::ops::Deref for Selected {
    type Target = Journal;
    fn deref(&self) -> &Journal {
        &self.journal
    }
}

impl std::ops::DerefMut for Selected {
    fn deref_mut(&mut self) -> &mut Journal {
        &mut self.journal
    }
}

pub(super) fn key(repository: RepositoryId, actor: PrincipalId, request: RequestId) -> String {
    format!("{repository}:{actor}:{request}")
}

impl Selected {
    pub fn open(path: &Path, installation: &str, create: bool) -> Result<Option<Self>> {
        let (root, new) = match std::fs::symlink_metadata(path) {
            Ok(_) => (Root::open(path, LAYOUT).map_err(failure)?, false),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                if !create {
                    return Ok(None);
                }
                (Root::create(path, LAYOUT).map_err(failure)?, true)
            }
            Err(_) => return Err(Error::Unavailable),
        };
        let gate = root.gate().map_err(failure)?;
        let (journal, stamp) = if new {
            (
                Journal {
                    version: 1,
                    installation: installation.to_owned(),
                    requests: BTreeMap::new(),
                    snapshots: BTreeMap::new(),
                },
                None,
            )
        } else {
            let (bytes, stamp) = root.read(&gate).map_err(failure)?;
            (
                serde_json::from_slice(&bytes).map_err(|_| Error::Unavailable)?,
                Some(stamp),
            )
        };
        if journal.version != 1
            || journal.installation != installation
            || journal.requests.len() > MAX_REQUESTS
            || journal.snapshots.len() > journal.requests.len()
            || journal.requests.iter().any(|(id, intent)| {
                !valid_id(&intent.preview)
                    || journal
                        .snapshots
                        .get(&intent.snapshot)
                        .is_none_or(|snapshot| {
                            !id.starts_with(&format!("{}:", snapshot.repository))
                        })
            })
            || journal.snapshots.iter().any(|(key, snapshot)| {
                key.len() != 64
                    || !key.bytes().all(|value| value.is_ascii_hexdigit())
                    || !valid_id(&snapshot.session)
                    || snapshot
                        .pending
                        .as_ref()
                        .is_some_and(|intent| intent.validate().is_err())
            })
        {
            return Err(Error::Unavailable);
        }
        let mut selected = Self {
            root,
            gate,
            stamp,
            journal,
        };
        if new {
            selected.persist()?;
        }
        Ok(Some(selected))
    }

    pub fn persist(&mut self) -> Result<()> {
        let bytes = serde_json::to_vec(&self.journal).map_err(|_| Error::Unavailable)?;
        self.root
            .persist(&self.gate, &bytes, self.stamp)
            .map_err(failure)?;
        self.stamp = Some(self.root.read(&self.gate).map_err(|_| Error::Unknown)?.1);
        Ok(())
    }

    pub fn sync(&self) -> Result<()> {
        self.root
            .sync_selected(&self.gate, self.stamp.ok_or(Error::Unavailable)?)
            .map_err(failure)
    }
}

fn failure(error: files::Error) -> Error {
    match error {
        files::Error::Capacity => Error::Capacity,
        files::Error::Unavailable => Error::Unavailable,
        files::Error::OutcomeUnknown => Error::Unknown,
    }
}
