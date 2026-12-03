//! First-party browser sessions. Repository bearer policy remains authoritative.
use crate::*;
use axum::{
    Extension, Json,
    extract::DefaultBodyLimit,
    routing::{get, post},
};
use schemars::JsonSchema;

pub const COOKIE: &str = "__Host-jj-store-session";

#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct PasskeyChallenge {
    pub ceremony_id: String,
    pub public_key: serde_json::Value,
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct PasskeySummary {
    pub id: String,
    pub label: String,
    pub created_at: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PasskeyError {
    Unsupported,
    Invalid,
    NotFound,
    Conflict,
    Limit,
    Unavailable,
}

#[async_trait::async_trait]
pub trait Sessions: Send + Sync {
    async fn create(&self, token: BearerToken) -> std::result::Result<String, ()>;
    async fn resolve(&self, id: &str) -> Option<BearerToken>;
    async fn revoke(&self, id: &str);
    fn passkeys_supported(&self) -> bool {
        false
    }
    async fn start_passkey_authentication(
        &self,
    ) -> std::result::Result<PasskeyChallenge, PasskeyError> {
        Err(PasskeyError::Unsupported)
    }
    async fn finish_passkey_authentication(
        &self,
        _ceremony_id: String,
        _credential: serde_json::Value,
    ) -> std::result::Result<BearerToken, PasskeyError> {
        Err(PasskeyError::Unsupported)
    }
    async fn list_passkeys(
        &self,
        _token: &BearerToken,
    ) -> std::result::Result<Vec<PasskeySummary>, PasskeyError> {
        Err(PasskeyError::Unsupported)
    }
    async fn start_passkey_registration(
        &self,
        _token: BearerToken,
        _label: String,
    ) -> std::result::Result<PasskeyChallenge, PasskeyError> {
        Err(PasskeyError::Unsupported)
    }
    async fn finish_passkey_registration(
        &self,
        _token: &BearerToken,
        _ceremony_id: String,
        _credential: serde_json::Value,
    ) -> std::result::Result<PasskeySummary, PasskeyError> {
        Err(PasskeyError::Unsupported)
    }
    async fn revoke_passkey(
        &self,
        _token: &BearerToken,
        _id: String,
    ) -> std::result::Result<(), PasskeyError> {
        Err(PasskeyError::Unsupported)
    }
}

#[derive(Clone)]
pub(crate) struct Credential {
    token: BearerToken,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Login {
    token: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Logout {}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct PasskeyStart {}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct PasskeyFinish {
    ceremony_id: String,
    credential: serde_json::Value,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct PasskeyRegistrationStart {
    label: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct PasskeyRevoke {
    id: String,
}

#[derive(Serialize, JsonSchema)]
struct PasskeyList {
    version: u32,
    supported: bool,
    passkeys: Vec<PasskeySummary>,
}

#[derive(Serialize, JsonSchema)]
struct Session {
    version: u32,
    authenticated: bool,
    passkeys: bool,
}

pub(super) fn router() -> Router<Arc<State>> {
    Router::new()
        .route("/session", get(status).post(login))
        .route("/session/logout", post(logout))
        .route(
            "/session/passkeys/authenticate/start",
            post(passkey_authentication_start),
        )
        .route(
            "/session/passkeys/authenticate/finish",
            post(passkey_authentication_finish),
        )
        .route("/session/passkeys", get(passkey_list))
        .route(
            "/session/passkeys/register/start",
            post(passkey_registration_start),
        )
        .route(
            "/session/passkeys/register/finish",
            post(passkey_registration_finish),
        )
        .route("/session/passkeys/revoke", post(passkey_revoke))
        .layer(DefaultBodyLimit::max(128 * 1024))
}

pub(super) fn document(document: &mut contract::Document) {
    document.browser_session_endpoint::<routes::Empty, Session>(
        "get",
        "/session",
        "browser_session",
    );
    document.browser_session_endpoint::<routes::Empty, Session>(
        "post",
        "/session",
        "browser_session_login",
    );
    document.body::<Login>("/v1/session", "post");
    document.browser_session_endpoint::<routes::Empty, Session>(
        "post",
        "/session/logout",
        "browser_session_logout",
    );
    document.body::<Logout>("/v1/session/logout", "post");
    document.browser_session_endpoint::<routes::Empty, PasskeyChallenge>(
        "post",
        "/session/passkeys/authenticate/start",
        "passkey_authentication_start",
    );
    document.body::<PasskeyStart>("/v1/session/passkeys/authenticate/start", "post");
    document.browser_session_endpoint::<routes::Empty, Session>(
        "post",
        "/session/passkeys/authenticate/finish",
        "passkey_authentication_finish",
    );
    document.body::<PasskeyFinish>("/v1/session/passkeys/authenticate/finish", "post");
    document.browser_session_endpoint::<routes::Empty, PasskeyList>(
        "get",
        "/session/passkeys",
        "passkey_list",
    );
    document.browser_session_endpoint::<routes::Empty, PasskeyChallenge>(
        "post",
        "/session/passkeys/register/start",
        "passkey_registration_start",
    );
    document.body::<PasskeyRegistrationStart>("/v1/session/passkeys/register/start", "post");
    document.browser_session_endpoint::<routes::Empty, PasskeySummary>(
        "post",
        "/session/passkeys/register/finish",
        "passkey_registration_finish",
    );
    document.body::<PasskeyFinish>("/v1/session/passkeys/register/finish", "post");
    document.browser_session_endpoint::<routes::Empty, PasskeyList>(
        "post",
        "/session/passkeys/revoke",
        "passkey_revoke",
    );
    document.body::<PasskeyRevoke>("/v1/session/passkeys/revoke", "post");
}

fn session_id(headers: &HeaderMap) -> Result<Option<String>> {
    let mut selected = None;
    for value in headers.get_all(header::COOKIE) {
        let value = value.to_str().map_err(|_| Error::denied())?;
        if value.len() > 4096 {
            return Err(Error::denied());
        }
        for pair in value.split(';') {
            let Some((name, value)) = pair.trim().split_once('=') else {
                return Err(Error::denied());
            };
            if name == COOKIE {
                if selected.is_some()
                    || value.len() != 64
                    || value.bytes().any(|b| !b.is_ascii_hexdigit())
                {
                    return Err(Error::denied());
                }
                selected = Some(value.to_ascii_lowercase());
            }
        }
    }
    Ok(selected)
}

pub(super) async fn authenticate(
    state: &State,
    request: &mut axum::extract::Request,
    websocket: bool,
) -> Result<()> {
    if !matches!(state.config.access, Access::Authenticated) {
        return Ok(());
    }
    let path = request.uri().path();
    if (((path == "/v1/session" || path == "/session")
        || path == "/v1/session/passkeys/authenticate/start"
        || path == "/session/passkeys/authenticate/start"
        || path == "/v1/session/passkeys/authenticate/finish"
        || path == "/session/passkeys/authenticate/finish")
        && request.method() == axum::http::Method::POST)
        || path == "/v1/session/logout"
        || path == "/session/logout"
    {
        return Ok(());
    }
    let Some(id) = session_id(request.headers())? else {
        return Ok(());
    };
    if request.headers().contains_key(header::AUTHORIZATION) {
        return Err(Error::denied());
    }
    let token = state
        .config
        .browser_sessions
        .as_ref()
        .ok_or_else(Error::denied)?
        .resolve(&id)
        .await
        .ok_or_else(|| Error::new(StatusCode::UNAUTHORIZED, "session_expired"))?;
    request.headers_mut().remove(header::COOKIE);
    request.extensions_mut().insert(Credential {
        token: token.clone(),
    });
    if !websocket {
        let mut value = format!("Bearer {}", token.expose().as_str())
            .parse::<axum::http::HeaderValue>()
            .map_err(|_| Error::denied())?;
        value.set_sensitive(true);
        request.headers_mut().insert(header::AUTHORIZATION, value);
    }
    Ok(())
}

async fn status(
    ExtractState(state): ExtractState<Arc<State>>,
    credential: Option<Extension<Credential>>,
) -> Result<Response> {
    if credential.is_none() {
        return Err(Error::new(StatusCode::UNAUTHORIZED, "session_required"));
    }
    Ok(Json(Session {
        version: 1,
        authenticated: true,
        passkeys: state
            .config
            .browser_sessions
            .as_ref()
            .is_some_and(|sessions| sessions.passkeys_supported()),
    })
    .into_response())
}

async fn login(
    ExtractState(state): ExtractState<Arc<State>>,
    headers: HeaderMap,
    args: routes::Input<routes::Empty>,
    Json(input): Json<Login>,
) -> Result<Response> {
    routes::input(args)?;
    if headers.contains_key(header::AUTHORIZATION) {
        return Err(Error::denied());
    }
    let previous = session_id(&headers)?;
    let token = BearerToken::parse(&input.token)
        .map_err(|_| Error::new(StatusCode::UNAUTHORIZED, "invalid_credential"))?;
    let mut authorization = HeaderMap::new();
    let mut value = format!("Bearer {}", token.expose().as_str())
        .parse::<axum::http::HeaderValue>()
        .map_err(|_| Error::invalid())?;
    value.set_sensitive(true);
    authorization.insert(header::AUTHORIZATION, value);
    repositories::list(&state, &authorization, None, 1).await?;
    let id = state
        .config
        .browser_sessions
        .as_ref()
        .ok_or_else(Error::unavailable)?
        .create(token)
        .await
        .map_err(|_| Error::unavailable())?;
    if let Some(previous) = previous {
        state
            .config
            .browser_sessions
            .as_ref()
            .expect("browser sessions used to create the replacement")
            .revoke(&previous)
            .await;
    }
    let mut response = Json(Session {
        version: 1,
        authenticated: true,
        passkeys: state
            .config
            .browser_sessions
            .as_ref()
            .is_some_and(|sessions| sessions.passkeys_supported()),
    })
    .into_response();
    response.headers_mut().insert(
        header::SET_COOKIE,
        format!("{COOKIE}={id}; Path=/; Secure; HttpOnly; SameSite=Strict; Max-Age=604800")
            .parse()
            .expect("bounded session cookie"),
    );
    Ok(response)
}

async fn logout(
    ExtractState(state): ExtractState<Arc<State>>,
    headers: HeaderMap,
    args: routes::Input<routes::Empty>,
    Json(_): Json<Logout>,
) -> Result<Response> {
    routes::input(args)?;
    if let Some(id) = session_id(&headers)?
        && let Some(sessions) = &state.config.browser_sessions
    {
        sessions.revoke(&id).await;
    }
    let mut response = Json(Session {
        version: 1,
        authenticated: false,
        passkeys: state
            .config
            .browser_sessions
            .as_ref()
            .is_some_and(|sessions| sessions.passkeys_supported()),
    })
    .into_response();
    response.headers_mut().insert(
        header::SET_COOKIE,
        format!("{COOKIE}=; Path=/; Secure; HttpOnly; SameSite=Strict; Max-Age=0")
            .parse()
            .expect("bounded session cookie"),
    );
    Ok(response)
}

fn passkey_error(error: PasskeyError, authentication: bool) -> Error {
    match error {
        PasskeyError::Unsupported => Error::new(StatusCode::NOT_FOUND, "passkeys_unavailable"),
        PasskeyError::Invalid if authentication => {
            Error::new(StatusCode::UNAUTHORIZED, "invalid_passkey")
        }
        PasskeyError::Invalid => Error::new(StatusCode::BAD_REQUEST, "invalid_passkey"),
        PasskeyError::NotFound => Error::new(StatusCode::NOT_FOUND, "passkey_not_found"),
        PasskeyError::Conflict => Error::new(StatusCode::CONFLICT, "passkey_conflict"),
        PasskeyError::Limit => Error::limit(),
        PasskeyError::Unavailable => Error::unavailable(),
    }
}

fn passkey_sessions(state: &State) -> Result<&Arc<dyn Sessions>> {
    let sessions = state
        .config
        .browser_sessions
        .as_ref()
        .ok_or_else(|| passkey_error(PasskeyError::Unsupported, false))?;
    if !sessions.passkeys_supported() {
        return Err(passkey_error(PasskeyError::Unsupported, false));
    }
    Ok(sessions)
}

async fn passkey_authentication_start(
    ExtractState(state): ExtractState<Arc<State>>,
    headers: HeaderMap,
    args: routes::Input<routes::Empty>,
    Json(_): Json<PasskeyStart>,
) -> Result<Response> {
    routes::input(args)?;
    if headers.contains_key(header::AUTHORIZATION) {
        return Err(Error::denied());
    }
    let challenge = passkey_sessions(&state)?
        .start_passkey_authentication()
        .await
        .map_err(|error| passkey_error(error, true))?;
    Ok(Json(challenge).into_response())
}

async fn passkey_authentication_finish(
    ExtractState(state): ExtractState<Arc<State>>,
    headers: HeaderMap,
    args: routes::Input<routes::Empty>,
    Json(input): Json<PasskeyFinish>,
) -> Result<Response> {
    routes::input(args)?;
    if headers.contains_key(header::AUTHORIZATION) {
        return Err(Error::denied());
    }
    let previous = session_id(&headers)?;
    let sessions = passkey_sessions(&state)?;
    let token = sessions
        .finish_passkey_authentication(input.ceremony_id, input.credential)
        .await
        .map_err(|error| passkey_error(error, true))?;
    let mut authorization = HeaderMap::new();
    let mut value = format!("Bearer {}", token.expose().as_str())
        .parse::<axum::http::HeaderValue>()
        .map_err(|_| Error::invalid())?;
    value.set_sensitive(true);
    authorization.insert(header::AUTHORIZATION, value);
    repositories::list(&state, &authorization, None, 1).await?;
    let id = sessions
        .create(token)
        .await
        .map_err(|_| Error::unavailable())?;
    if let Some(previous) = previous {
        sessions.revoke(&previous).await;
    }
    let mut response = Json(Session {
        version: 1,
        authenticated: true,
        passkeys: true,
    })
    .into_response();
    response.headers_mut().insert(
        header::SET_COOKIE,
        format!("{COOKIE}={id}; Path=/; Secure; HttpOnly; SameSite=Strict; Max-Age=604800")
            .parse()
            .expect("bounded session cookie"),
    );
    Ok(response)
}

async fn passkey_list(
    ExtractState(state): ExtractState<Arc<State>>,
    Extension(credential): Extension<Credential>,
    args: routes::Input<routes::Empty>,
) -> Result<Response> {
    routes::input(args)?;
    let passkeys = passkey_sessions(&state)?
        .list_passkeys(&credential.token)
        .await
        .map_err(|error| passkey_error(error, false))?;
    Ok(Json(PasskeyList {
        version: 1,
        supported: true,
        passkeys,
    })
    .into_response())
}

async fn passkey_registration_start(
    ExtractState(state): ExtractState<Arc<State>>,
    Extension(credential): Extension<Credential>,
    args: routes::Input<routes::Empty>,
    Json(input): Json<PasskeyRegistrationStart>,
) -> Result<Response> {
    routes::input(args)?;
    let challenge = passkey_sessions(&state)?
        .start_passkey_registration(credential.token, input.label)
        .await
        .map_err(|error| passkey_error(error, false))?;
    Ok(Json(challenge).into_response())
}

async fn passkey_registration_finish(
    ExtractState(state): ExtractState<Arc<State>>,
    Extension(credential): Extension<Credential>,
    args: routes::Input<routes::Empty>,
    Json(input): Json<PasskeyFinish>,
) -> Result<Response> {
    routes::input(args)?;
    let passkey = passkey_sessions(&state)?
        .finish_passkey_registration(&credential.token, input.ceremony_id, input.credential)
        .await
        .map_err(|error| passkey_error(error, false))?;
    Ok(Json(passkey).into_response())
}

async fn passkey_revoke(
    ExtractState(state): ExtractState<Arc<State>>,
    Extension(credential): Extension<Credential>,
    args: routes::Input<routes::Empty>,
    Json(input): Json<PasskeyRevoke>,
) -> Result<Response> {
    routes::input(args)?;
    let sessions = passkey_sessions(&state)?;
    sessions
        .revoke_passkey(&credential.token, input.id)
        .await
        .map_err(|error| passkey_error(error, false))?;
    let passkeys = sessions
        .list_passkeys(&credential.token)
        .await
        .map_err(|error| passkey_error(error, false))?;
    Ok(Json(PasskeyList {
        version: 1,
        supported: true,
        passkeys,
    })
    .into_response())
}

pub(crate) fn websocket_credential(value: Option<Extension<Credential>>) -> Option<BearerToken> {
    value.map(|Extension(value)| value.token)
}

#[cfg(test)]
mod tests;
