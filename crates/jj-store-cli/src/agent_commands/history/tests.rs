use super::{Client, Connection, Duration, HistoryPreviewHandle, preview_entries};
use clap::Subcommand as _;
use jj_store_model::RepositoryId;

#[tokio::test]
async fn failed_hosted_preview_page_is_canceled_before_returning() {
    use axum::{
        Json, Router,
        body::Body,
        http::{Request, StatusCode},
        response::{IntoResponse as _, Response},
        routing::any,
    };
    use jj_store_service::auth::BearerToken;
    use serde_json::json;
    use std::sync::{Arc, Mutex};

    let repository = RepositoryId::new([0xab; 16]);
    let preview = "cd".repeat(16);
    let calls: Arc<Mutex<Vec<(String, String)>>> = Default::default();
    let recorded = calls.clone();
    let app = Router::new().fallback(any(move |request: Request<Body>| {
        let recorded = recorded.clone();
        async move {
            assert_eq!(request.headers()["x-jj-store-protocol"], "1");
            assert!(
                request.headers()["authorization"]
                    .to_str()
                    .unwrap()
                    .starts_with("Bearer ")
            );
            let method = request.method().as_str().to_owned();
            let uri = request.uri().to_string();
            recorded.lock().unwrap().push((method.clone(), uri.clone()));
            let response: Response = if method == "GET" && uri.contains("/preview?") {
                (
                    StatusCode::BAD_REQUEST,
                    Json(json!({"version":1,"code":"invalid_history_source"})),
                )
                    .into_response()
            } else if method == "POST" && uri.contains("/preview/cancel?") {
                Json(json!({"enabled":true})).into_response()
            } else {
                StatusCode::NOT_FOUND.into_response()
            };
            response
        }
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endpoint = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let client = Client {
        http: reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(1))
            .build()
            .unwrap(),
        connection: Connection::new(&endpoint, repository, true, None).unwrap(),
        token: BearerToken::generate().unwrap(),
    };

    assert!(
        preview_entries(
            &client,
            &repository,
            &HistoryPreviewHandle {
                preview: preview.clone(),
            },
            Duration::from_secs(1),
        )
        .await
        .is_err()
    );
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].0, "GET");
    assert!(calls[0].1.contains(&format!("preview={preview}&offset=0")));
    assert_eq!(calls[1].0, "POST");
    assert!(
        calls[1]
            .1
            .contains(&format!("preview/cancel?preview={preview}"))
    );
    server.abort();
}

#[test]
fn hosted_history_keeps_jj_global_repository_separate() {
    let repository = "ab".repeat(16);
    let command = crate::commands::Extension::augment_subcommands(jj_cli::commands::default_app());
    let matches = command
        .try_get_matches_from([
            "jj",
            "-R",
            "/working-copy",
            "agent",
            "history",
            "preview",
            "--server",
            "https://store.example",
            "--repo",
            repository.as_str(),
            "--harness",
            "codex",
            "--file",
            "session.jsonl",
        ])
        .unwrap();
    assert_eq!(
        matches.get_one::<String>("repository").unwrap(),
        "/working-copy"
    );
    let preview = matches
        .subcommand_matches("agent")
        .unwrap()
        .subcommand_matches("history")
        .unwrap()
        .subcommand_matches("preview")
        .unwrap();
    assert_eq!(
        preview
            .get_one::<RepositoryId>("hosted-repository")
            .unwrap()
            .to_string(),
        repository
    );
    assert_eq!(
        preview.get_one::<String>("repository").unwrap(),
        "/working-copy"
    );
}
