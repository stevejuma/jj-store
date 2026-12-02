//! The historical snapshot format carries only the reviewed, sanitized entries.
use crate::*;

pub(super) fn normalize(
    batch: &SanitizedObservationBatchV1,
    output: &mut NormalizationBatchV1,
) -> Result<()> {
    let source = batch.source_instance_id;
    let integration = batch.integration;
    let native = source.to_string();
    let session_id =
        AgentSessionId::new(stable_id(source, integration, "history-session", &native));
    output.alias(alias(
        integration,
        source,
        NativeEntityKind::Session,
        native,
        AgentEntityRefV1::Session { session_id },
    ));
    output
        .records
        .push(NormalizedActivityRecordV1::SessionState(
            NormalizedSessionStateRecordV1 {
                source_sequence: 0,
                session_id,
                state: SessionState::Ended,
            },
        ));
    for observation in &batch.observations {
        if observation.source_kind != SourceKind::SessionExport
            || observation.source_trust != SourceTrust::ImportedArchive
            || observation.source_sequence == 0
        {
            return Err(Error::Invalid("history observation identity"));
        }
        let sequence = observation.source_sequence;
        let id = sequence.to_string();
        let value = super::value(observation).ok_or(Error::Invalid("history observation"))?;
        let text = value["text"]
            .as_str()
            .ok_or(Error::Invalid("history text"))?;
        match value["kind"].as_str() {
            Some(role @ ("user" | "assistant")) => {
                output.records.push(NormalizedActivityRecordV1::Message(
                    NormalizedMessageRecordV1 {
                        source_sequence: sequence,
                        session_id,
                        turn_id: None,
                        message_id: MessageId::new(stable_id(
                            source,
                            integration,
                            "history-message",
                            &id,
                        )),
                        role: if role == "user" {
                            MessageRole::User
                        } else {
                            MessageRole::Assistant
                        },
                        content: text_payload(text)?,
                    },
                ));
            }
            Some("tool") => {
                output
                    .records
                    .push(NormalizedActivityRecordV1::Tool(NormalizedToolRecordV1 {
                        source_sequence: sequence,
                        tool_call_id: ToolCallId::new(stable_id(
                            source,
                            integration,
                            "history-tool",
                            &id,
                        )),
                        session_id,
                        turn_id: None,
                        native_name: "Imported tool evidence".to_owned(),
                        kind: ToolKind::Other,
                        state: ToolState::Unknown,
                        capture_state: CaptureState::Observed,
                        permission_state: PermissionState::NotObserved,
                        input: None,
                        output: Some(text_payload(text)?),
                        conflicting_terminal_states: vec![],
                    }));
            }
            Some("omission") => output.diagnostic(
                NormalizationDiagnosticKind::UnsupportedEvent,
                "history-omission",
                Some(sequence),
            ),
            _ => return Err(Error::Invalid("history observation kind")),
        }
    }
    Ok(())
}
