//! Explicit repository-scoped history import from an authenticated client.
use super::{Result, id as random_id, preview, publication, valid_id};
use jj_agent::{IntegrationId, NormalizerProfileV1};
use jj_store_capture::transcript_sanitization::TranscriptSanitizer;
use jj_store_model::{PrincipalId, PublicationId, RepositoryId, RequestId};
use jj_store_service::{
    auth::Permission,
    capture_management::*,
    transport::{AgentDeltaRequest, PublishOutcome},
};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};
use tokio::{
    io::{AsyncReadExt as _, AsyncSeekExt as _, AsyncWriteExt as _},
    sync::{Mutex, Semaphore},
};

mod receipts;
#[cfg(all(test, unix))]
mod tests;
use receipts::{Intent, Selected, Snapshot};

struct Preview {
    actor: PrincipalId,
    repository: RepositoryId,
    harness: HistoryHarness,
    content: Option<Result<Content>>,
    canceled: Arc<AtomicBool>,
    expires: Instant,
    presented: usize,
}

struct Content {
    digest: [u8; 32],
    entries: Vec<HistoryEntry>,
}

struct FailedPreview {
    actor: PrincipalId,
    repository: RepositoryId,
    error: Error,
    expires: Instant,
}
impl Drop for Preview {
    fn drop(&mut self) {
        self.canceled.store(true, Ordering::Release);
    }
}

pub(crate) struct Manager {
    state: PathBuf,
    installation: String,
    previews: Arc<Mutex<HashMap<String, Preview>>>,
    failed_previews: Arc<Mutex<HashMap<String, FailedPreview>>>,
    confirm: Mutex<()>,
    upload_slots: Arc<Semaphore>,
}

impl Manager {
    pub fn new(state: &Path, installation: String) -> Self {
        Self {
            state: state.to_owned(),
            installation,
            previews: Arc::default(),
            failed_previews: Arc::default(),
            confirm: Mutex::default(),
            upload_slots: Arc::new(Semaphore::new(2)),
        }
    }

    fn receipts(&self, create: bool) -> Result<Option<Selected>> {
        Selected::open(
            &self.state.join("hosted-history"),
            &self.installation,
            create,
        )
    }

    async fn principal(destination: &HostedHistoryDestination) -> Result<PrincipalId> {
        destination
            .session
            .principal(Permission::Write)
            .await
            .map(|principal| principal.id())
            .map_err(|_| Error::Denied)
    }

    async fn available_previews(&self) -> tokio::sync::MutexGuard<'_, HashMap<String, Preview>> {
        let mut previews = self.previews.lock().await;
        previews.retain(|_, value| value.expires > Instant::now());
        previews
    }

    async fn available_failed_previews(
        &self,
    ) -> tokio::sync::MutexGuard<'_, HashMap<String, FailedPreview>> {
        let mut previews = self.failed_previews.lock().await;
        previews.retain(|_, value| value.expires > Instant::now());
        previews
    }

    async fn settle(
        destination: &HostedHistoryDestination,
        selected: &mut Selected,
        id: RequestId,
        key: &str,
    ) -> Result<HistoryImportStatus> {
        selected.sync()?;
        let snapshot = selected.snapshots.get(key).ok_or(Error::Unavailable)?;
        if let Some(prepared) = &snapshot.pending {
            if Self::principal(destination).await? != prepared.principal {
                return Err(Error::Denied);
            }
            match destination.session.publish_agent_delta(prepared).await {
                Ok(PublishOutcome::Committed(_)) => {}
                _ => return Err(Error::Unknown),
            }
            selected
                .snapshots
                .get_mut(key)
                .ok_or(Error::Unavailable)?
                .pending = None;
            selected.persist().map_err(|_| Error::Unknown)?;
        }
        Ok(selected.snapshots[key].status(id, true))
    }

    async fn prepare(
        destination: &HostedHistoryDestination,
        preview: &Preview,
        content: &Content,
    ) -> Result<(String, AgentDeltaRequest)> {
        let (identity, profile) = identity(preview, content);
        let (batch, session) = publication::snapshot_batch(
            preview.harness,
            &profile,
            identity,
            content.digest,
            &content.entries,
        )?;
        let session = session.to_string();
        let prepared = destination
            .session
            .prepare_agent_capture(
                RequestId::new(publication::digest_id(&identity, b"hosted-native-request")),
                PublicationId::new(publication::digest_id(&identity, b"hosted-publication")),
                &profile,
                &batch,
                session.as_bytes().to_vec(),
            )
            .await
            .map_err(|_| Error::Unavailable)?;
        Ok((session, prepared))
    }
}

fn identity(preview: &Preview, content: &Content) -> ([u8; 32], NormalizerProfileV1) {
    let profile = NormalizerProfileV1::history_snapshot(match preview.harness {
        HistoryHarness::Codex => IntegrationId::Codex,
        HistoryHarness::Cursor => IntegrationId::Cursor,
        HistoryHarness::OpenCode => IntegrationId::OpenCode,
    });
    let mut hash = Sha256::new_with_prefix(b"jj-store/hosted-history/v1\0");
    hash.update(preview.repository.as_bytes());
    hash.update(profile.identity().as_bytes());
    hash.update(content.digest);
    (hash.finalize().into(), profile)
}

#[async_trait::async_trait]
impl HostedHistory for Manager {
    async fn upload(
        &self,
        destination: HostedHistoryDestination,
        harness: HistoryHarness,
        reader: HostedHistoryReader,
        declared: Option<u64>,
    ) -> Result<HistoryPreviewHandle> {
        let actor = Self::principal(&destination).await?;
        if declared.is_some_and(|bytes| bytes == 0 || bytes > HOSTED_HISTORY_SOURCE_BYTES) {
            return Err(Error::Capacity);
        }
        let permit = self
            .upload_slots
            .clone()
            .try_acquire_owned()
            .map_err(|_| Error::Busy)?;
        let scratch = tempfile::tempfile_in(&self.state).map_err(|_| Error::Unavailable)?;
        let mut scratch = tokio::fs::File::from_std(scratch);
        let count = tokio::io::copy(
            &mut reader.take(HOSTED_HISTORY_SOURCE_BYTES + 1),
            &mut scratch,
        )
        .await
        .map_err(|_| Error::Invalid)?;
        if count > HOSTED_HISTORY_SOURCE_BYTES {
            return Err(Error::Capacity);
        }
        if count == 0 || declared.is_some_and(|bytes| bytes != count) {
            return Err(Error::Invalid);
        }
        scratch.flush().await.map_err(|_| Error::Unavailable)?;
        scratch.rewind().await.map_err(|_| Error::Unavailable)?;
        let scratch = scratch.into_std().await;
        if Self::principal(&destination).await? != actor {
            return Err(Error::Denied);
        }
        let preview = random_id()?;
        let canceled = Arc::new(AtomicBool::new(false));
        {
            let mut previews = self.available_previews().await;
            if previews.len() >= super::MAX_RESIDENT_PREVIEWS {
                return Err(Error::Busy);
            }
            previews.insert(
                preview.clone(),
                Preview {
                    actor,
                    repository: destination.repository,
                    harness,
                    content: None,
                    canceled: canceled.clone(),
                    expires: Instant::now() + super::EXPIRE,
                    presented: 0,
                },
            );
        }
        let state = self.state.clone();
        let previews = self.previews.clone();
        let failed_previews = self.failed_previews.clone();
        let handle = preview.clone();
        tokio::spawn(async move {
            let content = tokio::task::spawn_blocking(move || {
                let _permit = permit;
                let receipts = state.join("hosted-history");
                let cache = state.join("hosted-history-redaction");
                let temporary = std::env::temp_dir();
                // Broader state redaction covers temporary files when the scopes overlap.
                let temporary = if temporary == state || temporary == receipts {
                    &cache
                } else {
                    &temporary
                };
                let privacy = TranscriptSanitizer::new(&receipts, &state, temporary, &cache)
                    .map_err(|_| Error::Unavailable)?;
                let (digest, entries) = preview::read_upload(scratch, harness, &privacy, &canceled)
                    .map_err(|_| Error::Invalid)?;
                Ok(Content { digest, entries })
            })
            .await
            .unwrap_or(Err(Error::Unavailable));
            let mut previews = previews.lock().await;
            match content {
                Ok(content) => {
                    if let Some(slot) = previews.get_mut(&handle) {
                        slot.content = Some(Ok(content));
                    }
                }
                Err(error) => {
                    if let Some(preview) = previews.get(&handle) {
                        let mut failed = failed_previews.lock().await;
                        failed.retain(|_, value| value.expires > Instant::now());
                        if failed.len() >= super::MAX_RESIDENT_PREVIEWS
                            && let Some(oldest) = failed
                                .iter()
                                .min_by_key(|(_, value)| value.expires)
                                .map(|(id, _)| id.clone())
                        {
                            failed.remove(&oldest);
                        }
                        failed.insert(
                            handle.clone(),
                            FailedPreview {
                                actor: preview.actor,
                                repository: preview.repository,
                                error,
                                expires: preview.expires,
                            },
                        );
                        previews.remove(&handle);
                    }
                }
            }
        });
        Ok(HistoryPreviewHandle { preview })
    }

    async fn page(
        &self,
        destination: HostedHistoryDestination,
        query: HistoryPreviewQuery,
    ) -> Result<HistoryPreviewPage> {
        let actor = Self::principal(&destination).await?;
        let mut previews = self.available_previews().await;
        let Some(preview) = previews
            .get_mut(&query.preview)
            .filter(|entry| entry.actor == actor && entry.repository == destination.repository)
        else {
            drop(previews);
            let mut failed = self.available_failed_previews().await;
            let error = failed
                .get(&query.preview)
                .filter(|entry| entry.actor == actor && entry.repository == destination.repository)
                .map(|entry| entry.error);
            if error.is_some() {
                failed.remove(&query.preview);
            }
            return Err(error.unwrap_or(Error::SourceStale));
        };
        let mut page = HistoryPreviewPage {
            preview: query.preview,
            repository: destination.repository,
            offset: query.offset,
            entries: Vec::new(),
            next: None,
            reading: true,
            ready_to_import: false,
        };
        let Some(content) = &preview.content else {
            return if query.offset == 0 {
                Ok(page)
            } else {
                Err(Error::Invalid)
            };
        };
        let content = content.as_ref().map_err(|error| *error)?;
        if query.offset > preview.presented || query.offset >= content.entries.len() {
            return Err(Error::Invalid);
        }
        let end = (query.offset + super::PREVIEW_PAGE_SIZE).min(content.entries.len());
        preview.presented = preview.presented.max(end);
        page.entries = content.entries[query.offset..end].to_vec();
        page.next = (end < content.entries.len()).then_some(end);
        page.reading = false;
        page.ready_to_import = page.next.is_none();
        Ok(page)
    }

    async fn cancel(
        &self,
        destination: HostedHistoryDestination,
        query: HistoryPreviewHandle,
    ) -> Result<HistorySettings> {
        let actor = Self::principal(&destination).await?;
        let mut previews = self.available_previews().await;
        if previews
            .get(&query.preview)
            .is_some_and(|entry| entry.actor == actor && entry.repository == destination.repository)
        {
            previews.remove(&query.preview);
        }
        drop(previews);
        let mut failed = self.available_failed_previews().await;
        if failed
            .get(&query.preview)
            .is_some_and(|entry| entry.actor == actor && entry.repository == destination.repository)
        {
            failed.remove(&query.preview);
        }
        Ok(HistorySettings { enabled: true })
    }

    async fn confirm(
        &self,
        destination: HostedHistoryDestination,
        command: HistoryImportCommand,
    ) -> Result<HistoryImportStatus> {
        let actor = Self::principal(&destination).await?;
        let id = command.request_id;
        if !valid_id(&id.to_string()) {
            return Err(Error::Invalid);
        }
        let _gate = self.confirm.lock().await;
        let selected = self.receipts(false)?;
        let request = receipts::key(destination.repository, actor, id);
        if let Some(mut selected) = selected
            && let Some(intent) = selected.requests.get(&request)
        {
            if command
                .preview
                .as_ref()
                .is_some_and(|value| *value != intent.preview)
            {
                return Err(Error::Conflict);
            }
            let key = intent.snapshot.clone();
            return Self::settle(&destination, &mut selected, id, &key).await;
        }
        let handle = command.preview.ok_or(Error::SourceStale)?;
        let mut previews = self.available_previews().await;
        let preview = previews
            .get(&handle)
            .filter(|entry| entry.actor == actor && entry.repository == destination.repository)
            .ok_or(Error::SourceStale)?;
        let content = preview
            .content
            .as_ref()
            .and_then(|result| result.as_ref().ok())
            .filter(|content| preview.presented == content.entries.len())
            .ok_or(Error::SourceStale)?;
        let key = hex::encode(identity(preview, content).0);
        let mut selected = self.receipts(true)?.ok_or(Error::Unavailable)?;
        if selected.requests.len() >= receipts::MAX_REQUESTS {
            return Err(Error::Capacity);
        }
        if let Some(snapshot) = selected.snapshots.get(&key) {
            if snapshot
                .pending
                .as_ref()
                .is_some_and(|value| value.principal != actor)
            {
                return Err(Error::Busy);
            }
        } else {
            let (session, pending) = Self::prepare(&destination, preview, content).await?;
            selected.snapshots.insert(
                key.clone(),
                Snapshot {
                    repository: destination.repository,
                    session,
                    pending: Some(pending),
                },
            );
        }
        if Self::principal(&destination).await? != actor {
            return Err(Error::Denied);
        }
        selected.requests.insert(
            request,
            Intent {
                preview: handle.clone(),
                snapshot: key.clone(),
            },
        );
        selected.persist()?;
        previews.remove(&handle);
        drop(previews);
        Self::settle(&destination, &mut selected, id, &key).await
    }

    async fn status(
        &self,
        destination: HostedHistoryDestination,
        query: HistoryImportQuery,
    ) -> Result<HistoryImportStatus> {
        let actor = Self::principal(&destination).await?;
        let _gate = self.confirm.lock().await;
        let selected = self.receipts(false)?.ok_or(Error::SourceStale)?;
        let request = receipts::key(destination.repository, actor, query.request_id);
        let intent = selected.requests.get(&request).ok_or(Error::SourceStale)?;
        let snapshot = selected
            .snapshots
            .get(&intent.snapshot)
            .ok_or(Error::Unavailable)?;
        let committed = match &snapshot.pending {
            Some(pending) => destination
                .session
                .agent_capture_committed(pending)
                .await
                .map_err(|_| Error::Unknown)?,
            None => true,
        };
        Ok(snapshot.status(query.request_id, committed))
    }
}
