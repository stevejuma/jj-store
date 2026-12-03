use super::*;
use jj_store_service::{
    directory::{
        Caller, Directory, DirectoryReceipt, DirectoryRequest, EmojiSelection, IdentityBinding,
        LibraryEmoji, Media, PublicProfile, UserProfile,
    },
    registry::{RegistrySnapshot, RepositoryEntry, RepositoryRegistry},
};
use std::{collections::BTreeMap, sync::Mutex};
use tokio_tungstenite::{
    connect_async,
    tungstenite::{Message as Wire, client::IntoClientRequest as _},
};
use tower::ServiceExt as _;

#[derive(Default)]
struct Registry;

#[async_trait::async_trait]
impl RepositoryRegistry for Registry {
    async fn snapshot(
        &self,
        _: Option<m::TokenId>,
    ) -> std::result::Result<RegistrySnapshot, jj_store_service::registry::Error> {
        Ok(RegistrySnapshot {
            generation: 1,
            repositories: Vec::<RepositoryEntry>::new(),
        })
    }

    async fn reserve(
        &self,
        _: m::RepositoryId,
        _: String,
    ) -> std::result::Result<(), jj_store_service::registry::Error> {
        unreachable!()
    }

    async fn register(
        &self,
        _: m::RepositoryId,
        _: String,
        _: Option<m::TokenId>,
    ) -> std::result::Result<(), jj_store_service::registry::Error> {
        unreachable!()
    }

    async fn token_candidate(
        &self,
        _: m::RepositoryId,
        _: m::TokenId,
        _: bool,
    ) -> std::result::Result<(), jj_store_service::registry::Error> {
        unreachable!()
    }
}

struct TestDirectory {
    token: m::TokenId,
    principal: m::PrincipalId,
}

impl TestDirectory {
    fn caller(&self, caller: &Caller) -> jj_store_service::directory::Result<m::PrincipalId> {
        match caller {
            Caller::Token(token) if token.id() == self.token => Ok(self.principal),
            _ => Err(jj_store_service::directory::Error::Denied),
        }
    }
}

#[async_trait::async_trait]
impl Directory for TestDirectory {
    async fn principal(
        &self,
        caller: &Caller,
    ) -> jj_store_service::directory::Result<m::PrincipalId> {
        self.caller(caller)
    }

    async fn profile(&self, _: &Caller) -> jj_store_service::directory::Result<UserProfile> {
        Err(jj_store_service::directory::Error::Denied)
    }

    async fn profiles(
        &self,
        _: &Caller,
        _: Vec<m::PrincipalId>,
    ) -> jj_store_service::directory::Result<Vec<PublicProfile>> {
        Err(jj_store_service::directory::Error::Denied)
    }

    async fn emojis(&self, _: &Caller) -> jj_store_service::directory::Result<Vec<LibraryEmoji>> {
        Err(jj_store_service::directory::Error::Denied)
    }

    async fn emoji_snapshot(
        &self,
        _: &Caller,
        _: m::RequestId,
        _: &str,
    ) -> jj_store_service::directory::Result<EmojiSelection> {
        Err(jj_store_service::directory::Error::Denied)
    }

    async fn media(&self, _: &Caller, _: &str) -> jj_store_service::directory::Result<Media> {
        Err(jj_store_service::directory::Error::Denied)
    }

    async fn execute(
        &self,
        _: &Caller,
        _: DirectoryRequest,
    ) -> jj_store_service::directory::Result<DirectoryReceipt> {
        Err(jj_store_service::directory::Error::Denied)
    }

    async fn receipt(
        &self,
        _: &Caller,
        _: m::RequestId,
    ) -> jj_store_service::directory::Result<Option<DirectoryReceipt>> {
        Err(jj_store_service::directory::Error::Denied)
    }

    async fn identities(
        &self,
        _: &Caller,
    ) -> jj_store_service::directory::Result<Vec<IdentityBinding>> {
        Err(jj_store_service::directory::Error::Denied)
    }

    async fn enroll(
        &self,
        _: &Caller,
        _: m::RequestId,
        _: m::PrincipalId,
        _: &BearerToken,
        _: Option<u64>,
    ) -> jj_store_service::directory::Result<DirectoryReceipt> {
        Err(jj_store_service::directory::Error::Denied)
    }

    async fn revoke(
        &self,
        _: &Caller,
        _: m::RequestId,
        _: m::TokenId,
    ) -> jj_store_service::directory::Result<DirectoryReceipt> {
        Err(jj_store_service::directory::Error::Denied)
    }
}

#[derive(Default)]
struct TestSessions {
    records: Mutex<BTreeMap<String, BearerToken>>,
}

#[async_trait::async_trait]
impl Sessions for TestSessions {
    async fn create(&self, token: BearerToken) -> std::result::Result<String, ()> {
        let id = format!("{:064x}", self.records.lock().unwrap().len() + 1);
        self.records.lock().unwrap().insert(id.clone(), token);
        Ok(id)
    }

    async fn resolve(&self, id: &str) -> Option<BearerToken> {
        self.records.lock().unwrap().get(id).cloned()
    }

    async fn revoke(&self, id: &str) {
        assert!(
            self.records.lock().unwrap().remove(id).is_some(),
            "logout attempted to revoke an unknown browser session"
        );
    }
}

struct TestPasskeys {
    sessions: TestSessions,
    token: BearerToken,
    ceremony: Mutex<bool>,
}

#[async_trait::async_trait]
impl Sessions for TestPasskeys {
    async fn create(&self, token: BearerToken) -> std::result::Result<String, ()> {
        self.sessions.create(token).await
    }

    async fn resolve(&self, id: &str) -> Option<BearerToken> {
        self.sessions.resolve(id).await
    }

    async fn revoke(&self, id: &str) {
        self.sessions.revoke(id).await;
    }

    fn passkeys_supported(&self) -> bool {
        true
    }

    async fn start_passkey_authentication(
        &self,
    ) -> std::result::Result<PasskeyChallenge, PasskeyError> {
        *self.ceremony.lock().unwrap() = true;
        Ok(PasskeyChallenge {
            ceremony_id: "12".repeat(32),
            public_key: serde_json::json!({"publicKey":{"challenge":"example"}}),
        })
    }

    async fn finish_passkey_authentication(
        &self,
        ceremony_id: String,
        _: serde_json::Value,
    ) -> std::result::Result<BearerToken, PasskeyError> {
        if ceremony_id != "12".repeat(32) || !std::mem::take(&mut *self.ceremony.lock().unwrap()) {
            return Err(PasskeyError::Invalid);
        }
        Ok(self.token.clone())
    }
}

fn request(method: &str, path: &str, content_length: usize) -> axum::http::request::Builder {
    axum::http::Request::builder()
        .method(method)
        .uri(path)
        .header(header::HOST, "jj.ju.ma")
        .header(header::ORIGIN, "https://jj.ju.ma")
        .header(PROTOCOL_HEADER, "1")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::CONTENT_LENGTH, content_length.to_string())
}

#[tokio::test]
async fn forwarded_headers_never_replace_the_configured_public_authority() {
    let root = tempfile::tempdir().unwrap();
    let api = HttpApi::with_search(
        None,
        root.path().into(),
        Config {
            origin: "https://jj.ju.ma".into(),
            ..Default::default()
        },
        BTreeMap::new(),
    )
    .unwrap();
    let admitted = axum::http::Request::builder()
        .method("GET")
        .uri("/v1/bootstrap")
        .header(header::HOST, "jj.ju.ma")
        .header(header::ORIGIN, "https://jj.ju.ma")
        .header(PROTOCOL_HEADER, "1")
        .header("forwarded", "for=192.0.2.1;host=evil.invalid;proto=http")
        .header("x-forwarded-host", "evil.invalid")
        .header("x-forwarded-proto", "http")
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        api.clone()
            .router()
            .oneshot(admitted)
            .await
            .unwrap()
            .status(),
        StatusCode::OK,
        "forwarding metadata is ignored when the preserved Host and Origin are exact",
    );

    let denied = axum::http::Request::builder()
        .method("GET")
        .uri("/v1/bootstrap")
        .header(header::HOST, "internal:8080")
        .header(header::ORIGIN, "https://jj.ju.ma")
        .header(PROTOCOL_HEADER, "1")
        .header("forwarded", "host=jj.ju.ma;proto=https")
        .header("x-forwarded-host", "jj.ju.ma")
        .header("x-forwarded-proto", "https")
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        api.router().oneshot(denied).await.unwrap().status(),
        StatusCode::FORBIDDEN,
        "forwarded authority cannot repair an incorrect Host header",
    );
}

#[tokio::test]
async fn login_cookie_authenticates_reads_conflicts_with_bearer_and_logout_revokes() {
    let root = tempfile::tempdir().unwrap();
    let token = BearerToken::generate().unwrap();
    let sessions = Arc::new(TestSessions::default());
    let api = HttpApi::with_search(
        None,
        root.path().into(),
        Config {
            origin: "https://jj.ju.ma".into(),
            registry: Some(Arc::new(Registry)),
            directory: Some(Arc::new(TestDirectory {
                token: token.id(),
                principal: m::PrincipalId::new([7; 16]),
            })),
            browser_sessions: Some(sessions.clone()),
            ..Default::default()
        },
        BTreeMap::new(),
    )
    .unwrap();
    let previous = Sessions::create(sessions.as_ref(), token.clone())
        .await
        .unwrap();
    let exposed = token.expose();
    let login_body = serde_json::json!({"token": exposed.as_str()}).to_string();
    let login = request("POST", "/v1/session", login_body.len())
        .header(header::COOKIE, format!("{COOKIE}={previous}"))
        .body(Body::from(login_body))
        .unwrap();
    let response = api.router().oneshot(login).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let set_cookie = response.headers()[header::SET_COOKIE].to_str().unwrap();
    assert!(set_cookie.contains("Path=/"));
    assert!(set_cookie.contains("Secure"));
    assert!(set_cookie.contains("HttpOnly"));
    assert!(set_cookie.contains("SameSite=Strict"));
    let cookie = set_cookie.split(';').next().unwrap().to_owned();
    assert!(!sessions.records.lock().unwrap().contains_key(&previous));
    assert_eq!(sessions.records.lock().unwrap().len(), 1);

    let repositories = axum::http::Request::builder()
        .uri("/v1/repositories")
        .header(header::HOST, "jj.ju.ma")
        .header(header::ORIGIN, "https://jj.ju.ma")
        .header(PROTOCOL_HEADER, "1")
        .header(header::COOKIE, &cookie)
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        api.router().oneshot(repositories).await.unwrap().status(),
        StatusCode::OK
    );

    let conflict = axum::http::Request::builder()
        .uri("/v1/repositories")
        .header(header::HOST, "jj.ju.ma")
        .header(header::ORIGIN, "https://jj.ju.ma")
        .header(PROTOCOL_HEADER, "1")
        .header(header::COOKIE, &cookie)
        .header(
            header::AUTHORIZATION,
            format!("Bearer {}", exposed.as_str()),
        )
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        api.router().oneshot(conflict).await.unwrap().status(),
        StatusCode::FORBIDDEN
    );

    let logout = request("POST", "/v1/session/logout", 2)
        .header(header::COOKIE, &cookie)
        .body(Body::from("{}"))
        .unwrap();
    let response = api.router().oneshot(logout).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        response.headers()[header::SET_COOKIE]
            .to_str()
            .unwrap()
            .contains("Max-Age=0")
    );
    assert!(sessions.records.lock().unwrap().is_empty());

    let stale = axum::http::Request::builder()
        .uri("/v1/session")
        .header(header::HOST, "jj.ju.ma")
        .header(header::ORIGIN, "https://jj.ju.ma")
        .header(PROTOCOL_HEADER, "1")
        .header(header::COOKIE, cookie)
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        api.router().oneshot(stale).await.unwrap().status(),
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn passkey_login_is_public_reauthorizes_and_issues_the_normal_session_cookie() {
    let root = tempfile::tempdir().unwrap();
    let token = BearerToken::generate().unwrap();
    let sessions = Arc::new(TestPasskeys {
        sessions: TestSessions::default(),
        token: token.clone(),
        ceremony: Mutex::new(false),
    });
    let api = HttpApi::with_search(
        None,
        root.path().into(),
        Config {
            origin: "https://jj.ju.ma".into(),
            registry: Some(Arc::new(Registry)),
            directory: Some(Arc::new(TestDirectory {
                token: token.id(),
                principal: m::PrincipalId::new([7; 16]),
            })),
            browser_sessions: Some(sessions.clone()),
            ..Default::default()
        },
        BTreeMap::new(),
    )
    .unwrap();
    let start = request("POST", "/v1/session/passkeys/authenticate/start", 2)
        .body(Body::from("{}"))
        .unwrap();
    let response = api.router().oneshot(start).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body = serde_json::json!({
        "ceremony_id": "12".repeat(32),
        "credential": {"id":"credential"}
    })
    .to_string();
    let finish = request(
        "POST",
        "/v1/session/passkeys/authenticate/finish",
        body.len(),
    )
    .body(Body::from(body))
    .unwrap();
    let response = api.router().oneshot(finish).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let cookie = response.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    assert_eq!(sessions.sessions.records.lock().unwrap().len(), 1);

    let repositories = axum::http::Request::builder()
        .uri("/v1/repositories")
        .header(header::HOST, "jj.ju.ma")
        .header(header::ORIGIN, "https://jj.ju.ma")
        .header(PROTOCOL_HEADER, "1")
        .header(header::COOKIE, cookie)
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        api.router().oneshot(repositories).await.unwrap().status(),
        StatusCode::OK
    );
}

#[tokio::test]
async fn websocket_accepts_cookie_session_without_bearer_in_hello() {
    use futures::{SinkExt as _, StreamExt as _};

    let root = tempfile::tempdir().unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let token = BearerToken::generate().unwrap();
    let sessions = Arc::new(TestSessions::default());
    let id = Sessions::create(sessions.as_ref(), token.clone())
        .await
        .unwrap();
    let api = HttpApi::with_search(
        None,
        root.path().into(),
        Config {
            origin: origin.clone(),
            registry: Some(Arc::new(Registry)),
            directory: Some(Arc::new(TestDirectory {
                token: token.id(),
                principal: m::PrincipalId::new([7; 16]),
            })),
            browser_sessions: Some(sessions),
            ..Default::default()
        },
        BTreeMap::new(),
    )
    .unwrap();
    let task = tokio::spawn(async move {
        axum::serve(listener, api.router()).await.unwrap();
    });
    let protocol = crate::application_events::websocket::PROTOCOL;
    let mut request = format!("{}/v1/events/ws", origin.replace("http:", "ws:"))
        .into_client_request()
        .unwrap();
    request
        .headers_mut()
        .insert(header::ORIGIN, origin.parse().unwrap());
    request
        .headers_mut()
        .insert(header::SEC_WEBSOCKET_PROTOCOL, protocol.parse().unwrap());
    request
        .headers_mut()
        .insert("sec-fetch-site", "same-origin".parse().unwrap());
    request
        .headers_mut()
        .insert("sec-fetch-mode", "websocket".parse().unwrap());
    request
        .headers_mut()
        .insert("sec-fetch-dest", "empty".parse().unwrap());
    request
        .headers_mut()
        .insert(header::COOKIE, format!("{COOKIE}={id}").parse().unwrap());
    let (mut socket, response) = connect_async(request).await.unwrap();
    assert_eq!(response.headers()[header::SEC_WEBSOCKET_PROTOCOL], protocol);
    socket
        .send(Wire::Text(
            serde_json::json!({"version":1,"token":null,"after":null})
                .to_string()
                .into(),
        ))
        .await
        .unwrap();
    let message = tokio::time::timeout(Duration::from_secs(2), socket.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    let frame: serde_json::Value = serde_json::from_str(message.to_text().unwrap()).unwrap();
    assert_eq!(frame["event"]["type"], "ready");
    task.abort();
}
