use crate::capture_journal_files::{self as files, Gate, Layout, Root, Stamp};
use jj_store_model::{PrincipalId, RepositoryId, RequestId};
use jj_store_service::{capture_management::*, transport::AgentDeltaRequest};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, io::ErrorKind, path::Path};

const LAYOUT: Layout = Layout {
    lock: "history.lock",
    temporary: ".history-",
    max_bytes: 4 * 1024 * 1024,
};
pub(super) const MAX_REQUESTS: usize = 1024;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Journal {
    installation: String,
    version: u32,
    pub enabled: bool,
    pub requests: BTreeMap<RequestId, Request>,
    pub snapshots: BTreeMap<String, Snapshot>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Request {
    pub actor: PrincipalId,
    pub preview: String,
    pub snapshot: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Snapshot {
    pub repository: RepositoryId,
    pub harness: HistoryHarness,
    pub source: [u8; 32],
    pub workspace_bindings: Vec<[u8; 32]>,
    pub session: String,
    pub phase: HistoryImportPhase,
    pub prepared: AgentDeltaRequest,
}

pub(super) struct Selected {
    root: Root,
    gate: Gate,
    stamp: Option<Stamp>,
    pub journal: Journal,
}

pub(super) fn open(
    path: &Path,
    installation: &str,
    initialize: bool,
) -> Result<Option<Selected>, Error> {
    let (root, created) = match std::fs::symlink_metadata(path) {
        Ok(_) => (Root::open(path, LAYOUT).map_err(failure)?, false),
        Err(error) if error.kind() == ErrorKind::NotFound && initialize => {
            (Root::create(path, LAYOUT).map_err(failure)?, true)
        }
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(Error::Unavailable),
    };
    let gate = root.gate().map_err(failure)?;
    let (journal, stamp) = match root.read(&gate) {
        Ok((bytes, stamp)) => (
            serde_json::from_slice::<Journal>(&bytes).map_err(|_| Error::Unavailable)?,
            Some(stamp),
        ),
        Err(_) if created => (
            Journal {
                installation: installation.to_owned(),
                version: 1,
                enabled: false,
                requests: BTreeMap::new(),
                snapshots: BTreeMap::new(),
            },
            None,
        ),
        Err(error) => return Err(failure(error)),
    };
    if journal.version != 1
        || journal.installation != installation
        || journal.requests.len() > MAX_REQUESTS
        || journal.snapshots.len() > journal.requests.len()
        || journal.requests.values().any(|request| {
            !super::valid_id(&request.preview)
                || journal
                    .snapshots
                    .get(&request.snapshot)
                    .is_none_or(|snapshot| snapshot.prepared.principal != request.actor)
        })
        || journal.snapshots.iter().any(|(key, snapshot)| {
            key.len() != 64
                || !key
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                || !super::valid_id(&snapshot.session)
                || snapshot.workspace_bindings.is_empty()
                || snapshot.workspace_bindings.len() > 32
                || snapshot.prepared.validate().is_err()
        })
    {
        return Err(Error::Unavailable);
    }
    Ok(Some(Selected {
        root,
        gate,
        stamp,
        journal,
    }))
}

impl Selected {
    pub fn persist(&mut self) -> Result<(), Error> {
        let bytes = serde_json::to_vec(&self.journal).map_err(|_| Error::Unavailable)?;
        self.root
            .persist(&self.gate, &bytes, self.stamp)
            .map_err(failure)?;
        self.stamp = Some(self.root.read(&self.gate).map_err(|_| Error::Unknown)?.1);
        Ok(())
    }
    pub fn sync(&self) -> Result<(), Error> {
        self.root
            .sync_selected(&self.gate, self.stamp.ok_or(Error::Unavailable)?)
            .map_err(failure)
    }
}

pub(super) fn status(id: RequestId, snapshot: &Snapshot) -> HistoryImportStatus {
    HistoryImportStatus {
        request_id: id,
        repository: snapshot.repository,
        phase: snapshot.phase,
        session: (snapshot.phase == HistoryImportPhase::Completed)
            .then(|| snapshot.session.clone()),
    }
}

fn failure(error: files::Error) -> Error {
    match error {
        files::Error::Capacity => Error::Capacity,
        files::Error::Unavailable => Error::Unavailable,
        files::Error::OutcomeUnknown => Error::Unknown,
    }
}
