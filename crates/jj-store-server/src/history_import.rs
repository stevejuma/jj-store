//! The installation owns one bounded browse/preview manager independent of live capture.
use crate::capture_admission::CaptureAdmission;
use jj_store_capture::transcript_sanitization::TranscriptSanitizer;
use jj_store_model::PrincipalId;
use jj_store_service::{
    administration::RepositoryHost,
    auth::Permission,
    capture_management::*,
    local_management::VerifiedCaptureWorkspace,
    transport::{self, NativeRequest},
};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use tokio::sync::Mutex;

mod browse;
pub(crate) mod hosted;
mod journal;
mod preview;
mod publication;
mod sources;

type Result<T> = std::result::Result<T, Error>;
const PAGE_SIZE: usize = 128;
const PREVIEW_PAGE_SIZE: usize = 32;
const EXPIRE: Duration = Duration::from_secs(300);
const MAX_RESIDENT_PREVIEWS: usize = 4;

pub(crate) struct HistoryOwner {
    host: RepositoryHost,
    admission: CaptureAdmission,
    path: PathBuf,
    home: PathBuf,
    codex_home: Option<PathBuf>,
    installation: String,
    state: Arc<Mutex<State>>,
    command: Mutex<()>,
    read_slots: Arc<tokio::sync::Semaphore>,
}

#[derive(Default)]
struct State {
    sources: HashMap<String, Candidate>,
    pages: HashMap<String, BrowsePage>,
    previews: HashMap<String, PreviewSlot>,
}

#[derive(Clone)]
struct Candidate {
    source: sources::Source,
    proof: VerifiedCaptureWorkspace,
    harness: HistoryHarness,
    source_identity: [u8; 32],
    metadata: HistorySource,
}
struct BrowsePage {
    harness: HistoryHarness,
    items: Vec<HistorySource>,
    limited: bool,
    expires: Instant,
}
struct PreviewSlot {
    actor: PrincipalId,
    candidate: Candidate,
    cancelled: Arc<AtomicBool>,
    expires: Instant,
    result: Option<Result<Arc<Prepared>>>,
    presented: bool,
}
impl State {
    fn clear(&mut self) {
        for preview in self.previews.values() {
            preview.cancelled.store(true, Ordering::Release);
        }
        *self = Self::default();
    }
}

struct Prepared {
    identity: [u8; 32],
    entries: Vec<HistoryEntry>,
    proofs: Vec<VerifiedCaptureWorkspace>,
    session: jj_agent::AgentSessionId,
    profile: jj_agent::NormalizerProfileV1,
    batch: jj_agent::SanitizedObservationBatchV1,
}

impl HistoryOwner {
    pub(crate) fn new(
        state: &Path,
        host: RepositoryHost,
        admission: CaptureAdmission,
        installation: String,
    ) -> Option<Self> {
        let home = PathBuf::from(std::env::var_os("HOME")?);
        if !cfg!(unix) || !home.is_absolute() {
            return None;
        }
        let codex_home = std::env::var_os("CODEX_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute());
        Some(Self {
            host,
            admission,
            path: state.join("agent-history-import"),
            home,
            codex_home,
            installation,
            state: Default::default(),
            command: Default::default(),
            read_slots: Arc::new(tokio::sync::Semaphore::new(2)),
        })
    }
    pub(crate) async fn cancel_previews(&self) {
        let mut state = self.state.lock().await;
        state.clear();
    }
    fn journal(&self, initialize: bool) -> Result<Option<journal::Selected>> {
        journal::open(&self.path, &self.installation, initialize)
    }
    fn state_enabled(&self) -> Result<bool> {
        Ok(self
            .journal(false)?
            .is_some_and(|value| value.journal.enabled))
    }
    fn enabled(&self) -> Result<()> {
        if self.state_enabled()? {
            Ok(())
        } else {
            Err(Error::Disabled)
        }
    }
    async fn bind(
        &self,
        actor: PrincipalId,
        proofs: &[VerifiedCaptureWorkspace],
    ) -> Result<NativeRequest> {
        browse::authorize(&self.host, &self.admission, actor, proofs).await
    }
}

fn id() -> Result<String> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|_| Error::Unavailable)?;
    Ok(hex::encode(bytes))
}
fn valid_id(value: &str) -> bool {
    value.len() == 32
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        && value.bytes().any(|b| b != b'0')
}
fn native_failure(error: transport::Error) -> Error {
    match error {
        transport::Error::Denied => Error::Denied,
        transport::Error::Conflict => Error::Conflict,
        transport::Error::Limit => Error::Capacity,
        transport::Error::Unknown => Error::Unknown,
        _ => Error::Unavailable,
    }
}

#[async_trait::async_trait]
impl CaptureHistory for HistoryOwner {
    async fn settings(&self, _actor: PrincipalId) -> Result<HistorySettings> {
        let _guard = self.command.lock().await;
        Ok(HistorySettings {
            enabled: self.state_enabled()?,
        })
    }
    async fn set_settings(
        &self,
        _actor: PrincipalId,
        requested: HistorySettings,
    ) -> Result<HistorySettings> {
        let _guard = self.command.lock().await;
        let mut state = self.state.lock().await;
        if let Some(mut selected) = self.journal(requested.enabled)? {
            selected.journal.enabled = requested.enabled;
            selected.persist()?;
        }
        if !requested.enabled {
            state.clear();
        }
        Ok(requested)
    }
    async fn discover(
        &self,
        actor: PrincipalId,
        query: HistorySourceQuery,
    ) -> Result<HistorySourcePage> {
        self.browse(actor, query).await
    }
    async fn start(
        &self,
        actor: PrincipalId,
        command: HistoryPreviewStart,
    ) -> Result<HistoryPreviewHandle> {
        self.start_preview(actor, &command.source).await
    }
    async fn page(
        &self,
        actor: PrincipalId,
        query: HistoryPreviewQuery,
    ) -> Result<HistoryPreviewPage> {
        self.preview_page(actor, query).await
    }
    async fn cancel(
        &self,
        actor: PrincipalId,
        command: HistoryPreviewHandle,
    ) -> Result<HistorySettings> {
        let _guard = self.command.lock().await;
        let mut state = self.state.lock().await;
        if state
            .previews
            .get(&command.preview)
            .is_some_and(|slot| slot.actor == actor)
            && let Some(slot) = state.previews.remove(&command.preview)
        {
            slot.cancelled.store(true, Ordering::Release);
        }
        Ok(HistorySettings {
            enabled: self.state_enabled()?,
        })
    }
    async fn submit(
        &self,
        actor: PrincipalId,
        command: HistoryImportCommand,
    ) -> Result<HistoryImportStatus> {
        self.submit_snapshot(actor, command).await
    }
    async fn inspect(
        &self,
        actor: PrincipalId,
        query: HistoryImportQuery,
    ) -> Result<HistoryImportStatus> {
        self.inspect_snapshot(actor, query.request_id).await
    }
}

#[cfg(all(test, unix))]
mod tests;
