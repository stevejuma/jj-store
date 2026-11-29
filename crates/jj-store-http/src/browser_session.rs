//! First-party browser sessions. Repository bearer policy remains authoritative.
use crate::*;
use axum::{
    Extension, Json,
    extract::DefaultBodyLimit,
    routing::{get, post},
};
use schemars::JsonSchema;

pub const COOKIE: &str = "__Host-jj-store-session";

#[async_trait::async_trait]
pub trait Sessions: Send + Sync {
    async fn create(&self, token: BearerToken) -> std::result::Result<String, ()>;
    async fn resolve(&self, id: &str) -> Option<BearerToken>;
    async fn revoke(&self, id: &str);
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

#[derive(Serialize, JsonSchema)]
struct Session {
    version: u32,
    authenticated: bool,
}

pub(super) fn router() -> Router<Arc<State>> {
    Router::new()
        .route("/session", get(status).post(login))
        .route("/session/logout", post(logout))
        .layer(DefaultBodyLimit::max(8192))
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
    if ((path == "/v1/session" || path == "/session")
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

async fn status(credential: Option<Extension<Credential>>) -> Result<Response> {
    if credential.is_none() {
        return Err(Error::new(StatusCode::UNAUTHORIZED, "session_required"));
    }
    Ok(Json(Session {
        version: 1,
        authenticated: true,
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

pub(crate) fn websocket_credential(value: Option<Extension<Credential>>) -> Option<BearerToken> {
    value.map(|Extension(value)| value.token)
}

#[cfg(test)]
mod tests;
