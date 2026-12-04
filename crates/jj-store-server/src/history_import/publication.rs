use super::*;
use jj_agent::{
    AgentEntityRefV1, CaptureBatchId, IntegrationId, ObservationId, SanitizedMediaType,
    SanitizedObservationBatchV1, SanitizedObservationV1, SanitizedPayloadV1,
    SanitizedRepresentation, SourceInstanceId, SourceKind, SourceTrust, normalize_batch,
};
use jj_store_model::{PublicationId, RequestId};
use jj_store_service::transport::PublishOutcome;
use sha2::{Digest, Sha256};

pub(super) fn prepare_batch(
    candidate: &Candidate,
    source_digest: [u8; 32],
    entries: Vec<HistoryEntry>,
    proofs: Vec<VerifiedCaptureWorkspace>,
) -> Result<Prepared> {
    let integration = match candidate.harness {
        HistoryHarness::Codex => IntegrationId::Codex,
        HistoryHarness::Cursor => IntegrationId::Cursor,
        HistoryHarness::OpenCode => IntegrationId::OpenCode,
    };
    let profile = jj_agent::NormalizerProfileV1::history_snapshot(integration);
    let mut hash = Sha256::new_with_prefix(b"jj-store/local-history-snapshot/v1\0");
    hash.update(candidate.metadata.repository.as_bytes());
    hash.update(candidate.source_identity);
    hash.update(source_digest);
    hash.update(profile.identity().as_bytes());
    for entry in &entries {
        let bytes = serde_json::to_vec(entry).map_err(|_| Error::Invalid)?;
        hash.update((bytes.len() as u64).to_be_bytes());
        hash.update(&bytes);
    }
    let identity = hash.finalize().into();
    let (batch, session) = snapshot_batch(
        candidate.harness,
        &profile,
        identity,
        source_digest,
        &entries,
    )?;
    Ok(Prepared {
        identity,
        entries,
        proofs,
        session,
        profile,
        batch,
    })
}

pub(super) fn snapshot_batch(
    harness: HistoryHarness,
    profile: &jj_agent::NormalizerProfileV1,
    identity: [u8; 32],
    source_digest: [u8; 32],
    entries: &[HistoryEntry],
) -> Result<(SanitizedObservationBatchV1, jj_agent::AgentSessionId)> {
    let mut observations = Vec::with_capacity(entries.len());
    for (index, entry) in entries.iter().enumerate() {
        let bytes = serde_json::to_vec(entry).map_err(|_| Error::Invalid)?;
        observations.push(SanitizedObservationV1 {
            observation_id: ObservationId::new(digest_id(
                &source_digest,
                &(index as u64).to_be_bytes(),
            )),
            source_sequence: index as u64 + 1,
            occurred_at_millis: None,
            source_kind: SourceKind::SessionExport,
            source_trust: SourceTrust::ImportedArchive,
            payload: SanitizedPayloadV1::new(SanitizedMediaType::Json, &bytes)
                .map_err(|_| Error::Invalid)?,
        });
    }
    let batch = SanitizedObservationBatchV1 {
        schema_version: 1,
        batch_id: CaptureBatchId::new(digest_id(&identity, b"capture")),
        integration: match harness {
            HistoryHarness::Codex => IntegrationId::Codex,
            HistoryHarness::Cursor => IntegrationId::Cursor,
            HistoryHarness::OpenCode => IntegrationId::OpenCode,
        },
        source_instance_id: SourceInstanceId::new(digest_id(&identity, b"source")),
        sanitizer_version: jj_store_capture::transcript_sanitization::TRANSCRIPT_POLICY.to_owned(),
        representation: SanitizedRepresentation::SanitizedNative,
        observations,
    };
    let normalized = normalize_batch(profile, &batch).map_err(|_| Error::Invalid)?;
    let session = normalized
        .aliases
        .iter()
        .find_map(|alias| match alias.target {
            AgentEntityRefV1::Session { session_id } => Some(session_id),
            _ => None,
        })
        .ok_or(Error::Invalid)?;
    Ok((batch, session))
}

pub(super) fn digest_id(snapshot: &[u8; 32], kind: &[u8]) -> [u8; 16] {
    let mut hash = Sha256::new_with_prefix(b"jj-store/local-history-id/v1\0");
    hash.update(snapshot);
    hash.update(kind);
    hash.finalize()[..16].try_into().expect("digest length")
}

impl HistoryOwner {
    pub(super) async fn submit_snapshot(
        &self,
        actor: PrincipalId,
        command: HistoryImportCommand,
    ) -> Result<HistoryImportStatus> {
        if !valid_id(&command.request_id.to_string())
            || command
                .preview
                .as_ref()
                .is_some_and(|preview| !valid_id(preview))
        {
            return Err(Error::Invalid);
        }
        let _guard = self.command.lock().await;
        let mut selected = self.journal(false)?.ok_or(Error::Disabled)?;
        if let Some(request) = selected.journal.requests.get(&command.request_id) {
            if request.actor != actor {
                return Err(Error::Denied);
            }
            if command
                .preview
                .as_ref()
                .is_some_and(|preview| *preview != request.preview)
            {
                return Err(Error::Conflict);
            }
            let key = request.snapshot.clone();
            selected.sync()?;
            return self
                .replay(actor, command.request_id, &key, &mut selected)
                .await;
        }
        let preview = command.preview.ok_or(Error::SourceStale)?;
        if !selected.journal.enabled {
            return Err(Error::Disabled);
        }
        if selected.journal.requests.len() == journal::MAX_REQUESTS {
            return Err(Error::Capacity);
        }
        let (candidate, viewed) = {
            let state = self.state.lock().await;
            let slot = state
                .previews
                .get(&preview)
                .filter(|slot| {
                    slot.actor == actor && slot.expires > Instant::now() && slot.presented
                })
                .ok_or(Error::SourceStale)?;
            let viewed = slot
                .result
                .as_ref()
                .and_then(|result| result.as_ref().ok())
                .ok_or(Error::SourceStale)?;
            (slot.candidate.clone(), viewed.clone())
        };
        let current = self
            .read_access()
            .prepare(actor, candidate.clone(), Arc::new(AtomicBool::new(false)))
            .await?;
        if current.identity != viewed.identity || current.proofs != viewed.proofs {
            return Err(Error::SourceStale);
        }
        let key = hex::encode(current.identity);
        let native = self.bind(actor, &current.proofs).await?;
        if let Some(existing) = selected.journal.snapshots.get(&key) {
            if existing.prepared.principal != actor {
                return Err(Error::Denied);
            }
        } else {
            let session = current.session.to_string();
            let prepared = native
                .prepare_agent_capture(
                    RequestId::new(digest_id(&current.identity, b"request")),
                    PublicationId::new(digest_id(&current.identity, b"publication")),
                    &current.profile,
                    &current.batch,
                    session.as_bytes().to_vec(),
                )
                .await
                .map_err(native_failure)?;
            let workspace_bindings = current
                .proofs
                .iter()
                .map(|proof| proof.binding_digest)
                .collect();
            selected.journal.snapshots.insert(
                key.clone(),
                journal::Snapshot {
                    repository: candidate.metadata.repository,
                    harness: candidate.harness,
                    source: candidate.source_identity,
                    workspace_bindings,
                    session,
                    phase: HistoryImportPhase::Accepted,
                    prepared,
                },
            );
        }
        self.bind(actor, &current.proofs).await?;
        selected.journal.requests.insert(
            command.request_id,
            journal::Request {
                actor,
                preview,
                snapshot: key.clone(),
            },
        );
        selected.persist()?;
        self.publish(actor, command.request_id, &key, &current, &mut selected)
            .await
    }

    async fn replay(
        &self,
        actor: PrincipalId,
        id: RequestId,
        key: &str,
        selected: &mut journal::Selected,
    ) -> Result<HistoryImportStatus> {
        let snapshot = selected
            .journal
            .snapshots
            .get(key)
            .ok_or(Error::Unavailable)?;
        let native = self
            .host
            .endpoint(snapshot.repository)
            .and_then(|endpoint| endpoint.bind_local_trusted(actor, Permission::Write))
            .map_err(native_failure)?;
        native.authorize(true).await.map_err(native_failure)?;
        if snapshot.phase == HistoryImportPhase::Completed {
            return Ok(journal::status(id, snapshot));
        }
        if native
            .agent_capture_committed(&snapshot.prepared)
            .await
            .map_err(native_failure)?
        {
            let snapshot = selected
                .journal
                .snapshots
                .get_mut(key)
                .ok_or(Error::Unavailable)?;
            snapshot.phase = HistoryImportPhase::Completed;
            let status = journal::status(id, snapshot);
            selected.persist().map_err(|_| Error::Unknown)?;
            return Ok(status);
        }
        if !selected.journal.enabled {
            let mut status = journal::status(id, snapshot);
            status.phase = HistoryImportPhase::Withheld;
            return Ok(status);
        }
        let found = self
            .scan(actor, snapshot.harness)
            .await?
            .0
            .into_iter()
            .find(|candidate| candidate.source_identity == snapshot.source);
        let current = if let Some(candidate) = found {
            self.read_access()
                .prepare(actor, candidate, Arc::new(AtomicBool::new(false)))
                .await
                .ok()
        } else {
            None
        };
        if let Some(current) = current
            && hex::encode(current.identity) == key
            && current
                .proofs
                .iter()
                .map(|proof| proof.binding_digest)
                .eq(snapshot.workspace_bindings.iter().copied())
        {
            return self.publish(actor, id, key, &current, selected).await;
        }
        let snapshot = selected
            .journal
            .snapshots
            .get_mut(key)
            .ok_or(Error::Unavailable)?;
        snapshot.phase = HistoryImportPhase::Withheld;
        let status = journal::status(id, snapshot);
        selected.persist().map_err(|_| Error::Unknown)?;
        Ok(status)
    }

    async fn publish(
        &self,
        actor: PrincipalId,
        id: RequestId,
        key: &str,
        current: &Prepared,
        selected: &mut journal::Selected,
    ) -> Result<HistoryImportStatus> {
        let snapshot = selected
            .journal
            .snapshots
            .get_mut(key)
            .ok_or(Error::Unavailable)?;
        if snapshot.phase == HistoryImportPhase::Completed {
            return Ok(journal::status(id, snapshot));
        }
        let native = self
            .bind(actor, &current.proofs)
            .await
            .map_err(|_| Error::Unknown)?;
        selected.sync().map_err(|_| Error::Unknown)?;
        let snapshot = selected
            .journal
            .snapshots
            .get_mut(key)
            .ok_or(Error::Unavailable)?;
        match native.publish_agent_delta(&snapshot.prepared).await {
            Ok(PublishOutcome::Committed(_)) => {
                snapshot.phase = HistoryImportPhase::Completed;
                let status = journal::status(id, snapshot);
                selected.persist().map_err(|_| Error::Unknown)?;
                Ok(status)
            }
            Ok(PublishOutcome::OutcomeUnknown { .. }) => Err(Error::Unknown),
            Err(
                transport::Error::Conflict | transport::Error::Denied | transport::Error::Limit,
            ) => {
                snapshot.phase = HistoryImportPhase::Withheld;
                let status = journal::status(id, snapshot);
                selected.persist().map_err(|_| Error::Unknown)?;
                Ok(status)
            }
            Err(_) => Err(Error::Unknown),
        }
    }

    pub(super) async fn inspect_snapshot(
        &self,
        actor: PrincipalId,
        id: RequestId,
    ) -> Result<HistoryImportStatus> {
        let _guard = self.command.lock().await;
        let selected = self.journal(false)?.ok_or(Error::Unavailable)?;
        let request = selected
            .journal
            .requests
            .get(&id)
            .ok_or(Error::Unavailable)?;
        if request.actor != actor {
            return Err(Error::Denied);
        }
        let snapshot = selected
            .journal
            .snapshots
            .get(&request.snapshot)
            .ok_or(Error::Unavailable)?;
        let native = self
            .host
            .endpoint(snapshot.repository)
            .and_then(|endpoint| endpoint.bind_local_trusted(actor, Permission::Write))
            .map_err(native_failure)?;
        native.authorize(true).await.map_err(native_failure)?;
        let mut status = journal::status(id, snapshot);
        if status.phase != HistoryImportPhase::Completed
            && native
                .agent_capture_committed(&snapshot.prepared)
                .await
                .map_err(native_failure)?
        {
            status.phase = HistoryImportPhase::Completed;
            status.session = Some(snapshot.session.clone());
        }
        Ok(status)
    }
}
