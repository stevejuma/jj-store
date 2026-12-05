use super::*;
use crate::capture_test_fixture::{A, B, Fixture, SECRET};
use std::{io::Cursor, time::Duration};

fn destination(
    fixture: &Fixture,
    repo: RepositoryId,
    permission: Permission,
) -> HostedHistoryDestination {
    HostedHistoryDestination {
        repository: repo,
        session: fixture
            .host
            .endpoint(repo)
            .unwrap()
            .bind_local_trusted(fixture.authority.principal(), permission)
            .unwrap()
            .into_session(),
    }
}

async fn stage(
    manager: &Manager,
    fixture: &Fixture,
    harness: HistoryHarness,
    raw: &str,
) -> HistoryPreviewHandle {
    manager
        .upload(
            destination(fixture, A, Permission::Write),
            harness,
            Box::pin(Cursor::new(raw.as_bytes().to_vec())),
            Some(raw.len() as u64),
        )
        .await
        .unwrap()
}

async fn page(
    manager: &Manager,
    fixture: &Fixture,
    handle: &HistoryPreviewHandle,
) -> HistoryPreviewPage {
    tokio::time::timeout(Duration::from_secs(180), async {
        loop {
            let page = manager
                .page(
                    destination(fixture, A, Permission::Write),
                    HistoryPreviewQuery {
                        preview: handle.preview.clone(),
                        offset: 0,
                    },
                )
                .await
                .unwrap();
            if !page.reading {
                break page;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn failed_hosted_preview_is_evicted_without_client_cancel() {
    let fixture = Fixture::new(8 * 1024 * 1024).await;
    let manager = Manager::new(fixture.root.path(), "test-installation".into());
    let handle = stage(&manager, &fixture, HistoryHarness::Cursor, "not-json\n").await;

    tokio::time::timeout(Duration::from_secs(180), async {
        loop {
            if manager.previews.lock().await.is_empty() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap();
    assert!(manager.previews.lock().await.is_empty());
    assert_eq!(manager.failed_previews.lock().await.len(), 1);
    let query = HistoryPreviewQuery {
        preview: handle.preview,
        offset: 0,
    };
    assert!(matches!(
        manager
            .page(destination(&fixture, A, Permission::Write), query.clone())
            .await,
        Err(Error::Invalid)
    ));
    assert!(matches!(
        manager
            .page(destination(&fixture, A, Permission::Write), query)
            .await,
        Err(Error::SourceStale)
    ));
    assert!(manager.failed_previews.lock().await.is_empty());
}

#[tokio::test]
async fn hosted_uploads_are_scoped_sanitized_and_receipt_backed() {
    let fixture = Fixture::new(8 * 1024 * 1024).await;
    let manager = Manager::new(fixture.root.path(), "test-installation".into());
    let state = fixture.root.path().to_str().unwrap();
    let message = format!("Reviewed {SECRET} in {state}");
    fixture.message("upload", &message);
    let codex = std::fs::read_to_string(&fixture.transcript).unwrap();
    let cursor = format!(
        "{}\n",
        serde_json::json!({"role":"user","message":{"content":[{"type":"text","text":message}]}})
    );
    let opencode = format!(
        "{}\n{}\n",
        serde_json::json!({"format":OPENCODE_HISTORY_EXPORT}),
        serde_json::json!({"role":"assistant","parts":[{"type":"text","text":message}]})
    );
    for (index, (harness, source)) in [
        (HistoryHarness::Codex, codex),
        (HistoryHarness::Cursor, cursor),
        (HistoryHarness::OpenCode, opencode),
    ]
    .into_iter()
    .enumerate()
    {
        let handle = stage(&manager, &fixture, harness, &source).await;
        let query = HistoryPreviewQuery {
            preview: handle.preview.clone(),
            offset: 0,
        };
        assert!(matches!(
            manager
                .page(destination(&fixture, B, Permission::Write), query)
                .await,
            Err(Error::SourceStale)
        ));
        let displayed = page(&manager, &fixture, &handle).await;
        assert!(displayed.ready_to_import);
        let text = serde_json::to_string(&displayed).unwrap();
        assert!(text.contains("Reviewed"));
        assert!(!text.contains(SECRET));
        assert!(!text.contains(state));
        let id = RequestId::new([index as u8 + 1; 16]);
        let receipt = manager
            .confirm(
                destination(&fixture, A, Permission::Write),
                HistoryImportCommand {
                    request_id: id,
                    preview: Some(handle.preview),
                },
            )
            .await
            .unwrap();
        assert_eq!(receipt.phase, HistoryImportPhase::Completed);

        let restarted = Manager::new(fixture.root.path(), "test-installation".into());
        let recovered = restarted
            .confirm(
                destination(&fixture, A, Permission::Write),
                HistoryImportCommand {
                    request_id: id,
                    preview: None,
                },
            )
            .await
            .unwrap();
        assert_eq!(recovered.session, receipt.session);
        assert!(matches!(
            restarted
                .status(
                    destination(&fixture, A, Permission::Read),
                    HistoryImportQuery { request_id: id }
                )
                .await,
            Err(Error::Denied)
        ));
        let duplicate = stage(&restarted, &fixture, harness, &source).await;
        page(&restarted, &fixture, &duplicate).await;
        let duplicate = restarted
            .confirm(
                destination(&fixture, A, Permission::Write),
                HistoryImportCommand {
                    request_id: RequestId::new([index as u8 + 11; 16]),
                    preview: Some(duplicate.preview),
                },
            )
            .await
            .unwrap();
        assert_eq!(duplicate.session, receipt.session);
    }
    let oversized = manager
        .upload(
            destination(&fixture, A, Permission::Write),
            HistoryHarness::Codex,
            Box::pin(tokio::io::empty()),
            Some(HOSTED_HISTORY_SOURCE_BYTES + 1),
        )
        .await;
    assert!(matches!(oversized, Err(Error::Capacity)));
}
