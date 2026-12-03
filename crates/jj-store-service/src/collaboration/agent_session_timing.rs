use super::*;
use jj_store_wal::publication::{
    AgentEventId, AgentEventV1, AgentObjectV1, AgentSessionId, AgentSessionSnapshotV1,
    IntegrationId, NormalizerProfileV1, SanitizedMediaType, SanitizedObservationBatchV1,
    SanitizedObservationV1, SanitizedRepresentation, SourceKind, SourceTrust, normalized_event_id,
};

pub(super) const MAX_TIMING_EVENTS: usize = 4_096;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct SessionTiming {
    pub imported_snapshot: bool,
    pub first_activity_at_millis: Option<i64>,
    pub last_activity_at_millis: Option<i64>,
}

pub(crate) async fn resolve(
    store: &dyn wal::publication::AgentSnapshotRead,
    session: &AgentSessionSnapshotV1,
) -> Result<SessionTiming> {
    let mut timing = SessionTiming::default();
    let mut inspected = 0usize;
    for reference in &session.event_batches {
        let AgentObjectV1::EventBatch(batch) =
            store.read_object(*reference).await.map_err(map_wal)?
        else {
            return Err(Error::Corrupt);
        };
        timing.imported_snapshot |= batch.normalizer_version
            == NormalizerProfileV1::history_snapshot(session.integration).identity();
        let AgentObjectV1::ObservationBatch(evidence) =
            store.read_object(batch.evidence).await.map_err(map_wal)?
        else {
            return Err(Error::Corrupt);
        };
        if evidence.integration != session.integration {
            return Err(Error::Corrupt);
        }
        for event in &batch.events {
            let Some((event_id, kind)) = timing_event(event, session.session_id) else {
                continue;
            };
            inspected = inspected.checked_add(1).ok_or(Error::Limit)?;
            if inspected > MAX_TIMING_EVENTS {
                return Ok(SessionTiming::default());
            }
            let occurred_at_millis =
                event_at_millis(&evidence, &batch.normalizer_version, event_id, kind);
            if let Some(value) = occurred_at_millis {
                let end = evidence
                    .observations
                    .iter()
                    .find_map(|observation| {
                        (normalized_event_id(
                            evidence.source_instance_id,
                            evidence.integration,
                            observation.source_sequence,
                            kind,
                        ) == event_id)
                            .then(|| {
                                super::opencode_timing::completion(
                                    &evidence,
                                    &batch.normalizer_version,
                                    observation,
                                )
                            })
                            .flatten()
                    })
                    .unwrap_or(value);
                timing.first_activity_at_millis = Some(
                    timing
                        .first_activity_at_millis
                        .map_or(value, |current| current.min(value)),
                );
                timing.last_activity_at_millis = Some(
                    timing
                        .last_activity_at_millis
                        .map_or(end, |current| current.max(end)),
                );
            }
        }
    }
    Ok(timing)
}

pub(super) fn event_at_millis(
    evidence: &SanitizedObservationBatchV1,
    normalizer: &str,
    event_id: AgentEventId,
    kind: &str,
) -> Option<i64> {
    evidence.observations.iter().find_map(|observation| {
        (normalized_event_id(
            evidence.source_instance_id,
            evidence.integration,
            observation.source_sequence,
            kind,
        ) == event_id)
            .then(|| observed_at_millis(evidence, normalizer, observation))
            .flatten()
    })
}

// Earlier JSONL readers preserve the native timestamp in the immutable payload,
// leaving the optional observation field empty. Recover only matched evidence;
// do not rewrite capture batches or their durable recovery identities.
pub(super) fn observed_at_millis(
    evidence: &SanitizedObservationBatchV1,
    normalizer: &str,
    observation: &SanitizedObservationV1,
) -> Option<i64> {
    observation.occurred_at_millis.or_else(|| {
        if let Some(value) = super::opencode_timing::creation(evidence, normalizer, observation) {
            return Some(value);
        }
        let value = codex_record(evidence, normalizer, observation)?;
        let timestamp = value.get("record")?.get("timestamp")?.as_str()?;
        if timestamp.len() > 64 {
            return None;
        }
        chrono::DateTime::parse_from_rfc3339(timestamp)
            .ok()
            .map(|time| time.timestamp_millis())
    })
}

pub(super) fn codex_record(
    evidence: &SanitizedObservationBatchV1,
    normalizer: &str,
    observation: &SanitizedObservationV1,
) -> Option<serde_json::Value> {
    if evidence.integration != IntegrationId::Codex
        || evidence.representation != SanitizedRepresentation::SanitizedNative
        || observation.source_kind != SourceKind::Transcript
        || observation.source_trust != SourceTrust::LocalTranscript
        || observation.payload.media_type() != SanitizedMediaType::Json
    {
        return None;
    }
    let profile = [
        NormalizerProfileV1::codex_0_156_1(),
        NormalizerProfileV1::codex_desktop_0_159_2(),
    ]
    .into_iter()
    .find(|profile| profile.identity() == normalizer)?;
    let value: serde_json::Value = serde_json::from_slice(observation.payload.bytes()).ok()?;
    if value["capture_format"].as_str() != Some("codex-jsonl/v1")
        || value["product_version"].as_str() != Some(&profile.product_version)
    {
        return None;
    }
    Some(value)
}

fn timing_event(
    event: &AgentEventV1,
    session_id: AgentSessionId,
) -> Option<(AgentEventId, &'static str)> {
    match event {
        AgentEventV1::SessionStateChanged {
            event_id,
            session_id: actual,
            ..
        } if *actual == session_id => Some((*event_id, "session")),
        AgentEventV1::MessageCompleted {
            event_id,
            session_id: actual,
            ..
        } if *actual == session_id => Some((*event_id, "message")),
        AgentEventV1::ToolStateChanged {
            event_id,
            session_id: actual,
            ..
        } if *actual == session_id => Some((*event_id, "tool")),
        AgentEventV1::PermissionObserved {
            event_id,
            session_id: actual,
            ..
        } if *actual == session_id => Some((*event_id, "permission")),
        AgentEventV1::FileObserved {
            event_id,
            session_id: actual,
            ..
        } if *actual == session_id => Some((*event_id, "file")),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
