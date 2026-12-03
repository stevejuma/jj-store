use crate::*;
use axum::{Json, extract::DefaultBodyLimit, routing::get};
use jj_store_service::server_settings as settings;

fn manager(state: &State) -> Result<&Arc<dyn settings::ServerSettingsManager>> {
    if !matches!(state.config.access, Access::Authenticated) {
        return Err(Error::denied());
    }
    state
        .config
        .local_settings
        .as_ref()
        .ok_or_else(Error::unavailable)
}

pub(super) fn router() -> Router<Arc<State>> {
    Router::new()
        .route("/operator/settings", get(status).post(save))
        .layer(DefaultBodyLimit::max(144 * 1024))
}

async fn status(
    ExtractState(state): ExtractState<Arc<State>>,
    headers: HeaderMap,
    query: routes::Input<routes::Empty>,
) -> Result<Response> {
    routes::input(query)?;
    let caller = settings::Caller::Operator(crate::repositories::bearer(&headers)?);
    state.json(
        &manager(&state)?
            .status(caller)
            .await
            .map_err(server_settings::failure)?,
    )
}

async fn save(
    ExtractState(state): ExtractState<Arc<State>>,
    headers: HeaderMap,
    query: routes::Input<routes::Empty>,
    body: std::result::Result<
        Json<settings::SaveServerSettings>,
        axum::extract::rejection::JsonRejection,
    >,
) -> Result<Response> {
    routes::input(query)?;
    let Json(command) = body.map_err(|error| {
        if error.status() == StatusCode::PAYLOAD_TOO_LARGE {
            Error::limit()
        } else {
            Error::invalid()
        }
    })?;
    let caller = settings::Caller::Operator(crate::repositories::bearer(&headers)?);
    state.json(
        &manager(&state)?
            .save(caller, command)
            .await
            .map_err(server_settings::failure)?,
    )
}

pub(super) fn document(document: &mut crate::contract::Document) {
    use crate::contract::Reply;
    document.endpoint::<routes::Empty, settings::LocalServerSettings>(
        "get",
        "/operator/settings",
        "operator_server_settings",
        Reply::Json(200),
    );
    document.endpoint::<routes::Empty, settings::LocalServerSettings>(
        "post",
        "/operator/settings",
        "operator_server_save_settings",
        Reply::Json(200),
    );
    document.body::<settings::SaveServerSettings>("/v1/operator/settings", "post");
}
