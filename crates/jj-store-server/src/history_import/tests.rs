use super::*;
use crate::capture_test_fixture::{A, B, Fixture, SECRET};
use jj_store_model::RequestId;
use serde_json::json;
use std::fs;

async fn history_fixture() -> (Fixture, HistoryOwner, PrincipalId) {
    let fixture = Fixture::new(8 * 1024 * 1024).await;
    let home = fixture.root.path().join("home");
    fs::create_dir_all(home.join(".codex/sessions")).unwrap();
    let owner = HistoryOwner {
        host: fixture.host.clone(),
        admission: fixture.admission.clone(),
        path: fixture.root.path().join("history"),
        home,
        codex_home: None,
        installation: "ab".repeat(16),
        state: Default::default(),
        command: Default::default(),
        read_slots: Arc::new(tokio::sync::Semaphore::new(2)),
    };
    let actor = fixture.authority.principal();
    (fixture, owner, actor)
}

fn install_codex(fixture: &Fixture, owner: &HistoryOwner) -> PathBuf {
    let path = owner.home.join(".codex/sessions/rollout-test.jsonl");
    fs::copy(&fixture.transcript, &path).unwrap();
    path
}

async fn preview_fixture(owner: &HistoryOwner, actor: PrincipalId) -> HistoryPreviewHandle {
    let mut rows = owner
        .discover(
            actor,
            HistorySourceQuery {
                harness: HistoryHarness::Codex,
                cursor: None,
            },
        )
        .await
        .unwrap()
        .sources;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].repository, A);
    owner
        .start(
            actor,
            HistoryPreviewStart {
                source: rows.remove(0).selector,
            },
        )
        .await
        .unwrap()
}

async fn read_ready(
    owner: &HistoryOwner,
    actor: PrincipalId,
    handle: &HistoryPreviewHandle,
) -> Result<HistoryPreviewPage> {
    tokio::time::timeout(Duration::from_secs(180), async {
        loop {
            let page = owner
                .page(
                    actor,
                    HistoryPreviewQuery {
                        preview: handle.preview.clone(),
                        offset: 0,
                    },
                )
                .await?;
            if !page.reading {
                return Ok(page);
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    })
    .await
    .expect("preview resolves")
}

#[tokio::test]
async fn independent_history_redacts_publishes_and_recovers_exact_snapshot() {
    let (fixture, owner, actor) = history_fixture().await;
    fixture.message(
        "history",
        &format!(
            "Reviewed transcript {SECRET} and {}/src",
            fixture.workspace(A).display()
        ),
    );
    install_codex(&fixture, &owner);
    assert!(!owner.settings(actor).await.unwrap().enabled);
    assert!(matches!(
        owner
            .discover(
                actor,
                HistorySourceQuery {
                    harness: HistoryHarness::Codex,
                    cursor: None,
                }
            )
            .await,
        Err(Error::Disabled)
    ));
    owner
        .set_settings(actor, HistorySettings { enabled: true })
        .await
        .unwrap();
    let handle = preview_fixture(&owner, actor).await;
    let page = read_ready(&owner, actor, &handle).await.unwrap();
    assert!(page.ready_to_import);
    let rendered = serde_json::to_string(&page).unwrap();
    assert!(rendered.contains("Reviewed transcript"));
    assert!(!rendered.contains(SECRET));
    assert!(!rendered.contains(&fixture.workspace(A).display().to_string()));
    let first = RequestId::new([33; 16]);
    let (receipt, duplicate) = tokio::join!(
        owner.submit(
            actor,
            HistoryImportCommand {
                request_id: first,
                preview: Some(handle.preview.clone())
            }
        ),
        owner.submit(
            actor,
            HistoryImportCommand {
                request_id: RequestId::new([34; 16]),
                preview: Some(handle.preview)
            }
        ),
    );
    let receipt = receipt.unwrap();
    let duplicate = duplicate.unwrap();
    assert_eq!(receipt.phase, HistoryImportPhase::Completed);
    assert!(receipt.session.is_some());
    assert_eq!(duplicate.session, receipt.session);
    let session = fixture
        .host
        .endpoint(A)
        .unwrap()
        .bind_local_trusted(actor, Permission::Read)
        .unwrap()
        .into_session();
    let pager = jj_store_service::collaboration::AgentSessionPager::new(
        jj_store_service::pagination::Limits::default(),
        Arc::new(jj_store_service::auth::SystemClock),
    )
    .unwrap();
    let sessions = pager.begin(session.clone(), 10).await.unwrap();
    assert_eq!(sessions.sessions.len(), 1);
    let detail = pager
        .detail(session, sessions.sessions[0].session_id)
        .await
        .unwrap();
    let saved = serde_json::to_string(&detail).unwrap();
    assert!(saved.contains("Imported snapshot"));
    assert!(saved.contains("Reviewed transcript"));
    assert!(!saved.contains(SECRET));

    // Model the process stopping after native commit and before its local acknowledgement.
    {
        let mut retained = owner.journal(false).unwrap().unwrap();
        let key = retained.journal.requests[&first].snapshot.clone();
        retained.journal.snapshots.get_mut(&key).unwrap().phase = HistoryImportPhase::Accepted;
        retained.persist().unwrap();
    }
    let owner = HistoryOwner {
        state: Default::default(),
        command: Default::default(),
        ..owner
    };
    let inspected = owner
        .inspect(actor, HistoryImportQuery { request_id: first })
        .await
        .unwrap();
    assert_eq!(inspected.phase, HistoryImportPhase::Completed);
    let replay = owner
        .submit(
            actor,
            HistoryImportCommand {
                request_id: first,
                preview: None,
            },
        )
        .await
        .unwrap();
    assert_eq!(replay.session, receipt.session);
}

#[tokio::test]
async fn mixed_repository_and_changed_preview_do_not_publish() {
    let (fixture, owner, actor) = history_fixture().await;
    fixture.message("first", "Initially verified");
    let file = install_codex(&fixture, &owner);
    owner
        .set_settings(actor, HistorySettings { enabled: true })
        .await
        .unwrap();
    let handle = preview_fixture(&owner, actor).await;
    assert!(
        read_ready(&owner, actor, &handle)
            .await
            .unwrap()
            .ready_to_import
    );
    fixture.catalog(&[B]);
    assert!(matches!(
        owner
            .page(
                actor,
                HistoryPreviewQuery {
                    preview: handle.preview.clone(),
                    offset: 0
                }
            )
            .await,
        Err(Error::SourceStale)
    ));
    let denied = RequestId::new([45; 16]);
    assert!(
        owner
            .submit(
                actor,
                HistoryImportCommand {
                    request_id: denied,
                    preview: Some(handle.preview.clone()),
                }
            )
            .await
            .is_err()
    );
    assert!(
        owner
            .inspect(actor, HistoryImportQuery { request_id: denied })
            .await
            .is_err()
    );
    fixture.catalog(&[A, B]);
    fixture.append(json!({"type":"turn_context","payload":{"cwd":fixture.workspace(B)}}));
    fixture.message("second", "Foreign content");
    fs::copy(&fixture.transcript, file).unwrap();
    let request_id = RequestId::new([44; 16]);
    assert!(
        owner
            .submit(
                actor,
                HistoryImportCommand {
                    request_id,
                    preview: Some(handle.preview)
                }
            )
            .await
            .is_err()
    );
    assert!(
        owner
            .inspect(actor, HistoryImportQuery { request_id })
            .await
            .is_err()
    );
    let next = preview_fixture(&owner, actor).await;
    assert!(matches!(
        read_ready(&owner, actor, &next).await,
        Err(Error::Denied)
    ));
}

#[tokio::test]
async fn independent_history_accepts_cursor_and_sqlite_snapshots() {
    let (fixture, owner, actor) = history_fixture().await;
    owner
        .set_settings(actor, HistorySettings { enabled: true })
        .await
        .unwrap();
    let workspace = fixture.workspace(A);
    let cursor_folder = owner
        .home
        .join(".cursor/projects")
        .join(sources::cursor_key(&workspace))
        .join("agent-transcripts");
    fs::create_dir_all(&cursor_folder).unwrap();
    let native_workspace = owner
        .home
        .join("Library/Application Support/Cursor/User/workspaceStorage/example");
    fs::create_dir_all(&native_workspace).unwrap();
    fs::write(
        native_workspace.join("workspace.json"),
        serde_json::to_vec(&json!({
            "folder": url::Url::from_file_path(&workspace).unwrap().as_str(),
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(
        cursor_folder.join("12345678-1234-1234-1234-123456789abc.jsonl"),
        format!("{}\n", json!({"role":"assistant","message":{"content":[{"type":"text","text":"Cursor snapshot"}]}})),
    ).unwrap();

    let database_root = owner.home.join(".local/share/opencode");
    fs::create_dir_all(&database_root).unwrap();
    let database = rusqlite::Connection::open(database_root.join("opencode.db")).unwrap();
    database.execute_batch(r#"
        CREATE TABLE session (id TEXT, directory TEXT, title TEXT, version TEXT, time_created INTEGER, time_updated INTEGER);
        CREATE TABLE message (id TEXT, session_id TEXT, time_created INTEGER, data TEXT);
        CREATE TABLE part (id TEXT, message_id TEXT, session_id TEXT, time_created INTEGER, data TEXT);
        INSERT INTO message VALUES ('msg_history','ses_history',1,'{"role":"assistant"}');
        INSERT INTO part VALUES ('prt_history','msg_history','ses_history',1,'{"type":"text","text":"OpenCode snapshot"}');
    "#).unwrap();
    database
        .execute(
            "INSERT INTO session VALUES ('ses_history',?1,'OpenCode test','1.18.30',1,1)",
            [workspace.to_str().unwrap()],
        )
        .unwrap();
    drop(database);

    for (harness, expected, request) in [
        (HistoryHarness::Cursor, "Cursor snapshot", 77),
        (HistoryHarness::OpenCode, "OpenCode snapshot", 88),
    ] {
        let mut page = owner
            .discover(
                actor,
                HistorySourceQuery {
                    harness,
                    cursor: None,
                },
            )
            .await
            .unwrap();
        assert_eq!(page.sources.len(), 1);
        let selected = owner
            .start(
                actor,
                HistoryPreviewStart {
                    source: page.sources.remove(0).selector,
                },
            )
            .await
            .unwrap();
        let preview = read_ready(&owner, actor, &selected).await.unwrap();
        assert!(preview.ready_to_import);
        assert_eq!(preview.entries[0].text, expected);
        let receipt = owner
            .submit(
                actor,
                HistoryImportCommand {
                    request_id: RequestId::new([request; 16]),
                    preview: Some(selected.preview),
                },
            )
            .await
            .unwrap();
        assert_eq!(receipt.phase, HistoryImportPhase::Completed);
        if harness == HistoryHarness::OpenCode {
            let mut page = owner
                .discover(
                    actor,
                    HistorySourceQuery {
                        harness,
                        cursor: None,
                    },
                )
                .await
                .unwrap();
            let selected = owner
                .start(
                    actor,
                    HistoryPreviewStart {
                        source: page.sources.remove(0).selector,
                    },
                )
                .await
                .unwrap();
            assert!(
                read_ready(&owner, actor, &selected)
                    .await
                    .unwrap()
                    .ready_to_import
            );
            let database = rusqlite::Connection::open(database_root.join("opencode.db")).unwrap();
            database
                .execute(
                    "UPDATE part SET data = ?1",
                    [r#"{"type":"text","text":"Changed snapshot"}"#],
                )
                .unwrap();
            let changed = RequestId::new([89; 16]);
            assert!(matches!(
                owner
                    .submit(
                        actor,
                        HistoryImportCommand {
                            request_id: changed,
                            preview: Some(selected.preview),
                        }
                    )
                    .await,
                Err(Error::SourceStale)
            ));
            assert!(
                owner
                    .inspect(
                        actor,
                        HistoryImportQuery {
                            request_id: changed
                        }
                    )
                    .await
                    .is_err()
            );
        }
    }
}
