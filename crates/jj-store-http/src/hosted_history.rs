//! Authenticated repository upload and exact snapshot confirmation.
use crate::{contract::Reply, mutations::WriteContext, *};
use axum::{
    Json,
    extract::{DefaultBodyLimit, rejection::JsonRejection},
};
use futures::TryStreamExt as _;
use jj_store_service::capture_management::{self as history, *};

macro_rules! endpoints {
    ($register:ident) => {
        $register! {
            (get, capability, "/repos/{repo}/agent/history-imports/capability", "hosted_history_capability", routes::Empty, HostedHistoryCapability),
            (post, upload, "/repos/{repo}/agent/history-imports/preview", "hosted_history_upload", HostedHistoryUpload, HistoryPreviewHandle),
            (get, page, "/repos/{repo}/agent/history-imports/preview", "hosted_history_preview", HistoryPreviewQuery, HistoryPreviewPage),
            (post, cancel, "/repos/{repo}/agent/history-imports/preview/cancel", "hosted_history_cancel", HistoryPreviewHandle, HistorySettings),
            (post, confirm, "/repos/{repo}/agent/history-imports", "hosted_history_confirm", routes::Empty, HistoryImportStatus),
            (get, status, "/repos/{repo}/agent/history-imports", "hosted_history_status", HistoryImportQuery, HistoryImportStatus)
        }
    };
}

pub(super) fn router() -> Router<Arc<State>> {
    macro_rules! register {
        ($(($method:ident,$handler:ident,$path:literal,$id:literal,$query:ty,$response:ty)),*) => {
            Router::new()$(.route($path, axum::routing::$method($handler).layer(DefaultBodyLimit::max(4096))))*
        };
    }
    endpoints!(register)
}

pub(super) fn document(document: &mut crate::contract::Document) {
    macro_rules! register {
        ($(($method:ident,$handler:ident,$path:literal,$id:literal,$query:ty,$response:ty)),*) => {
            $(document.endpoint::<$query, $response>(stringify!($method), $path, $id, Reply::Json(200));)*
        };
    }
    endpoints!(register);
    document.body::<HistoryImportCommand>("/v1/repos/{repo}/agent/history-imports", "post");
}

fn admitted(
    state: &State,
    context: Context,
) -> crate::Result<(&dyn HostedHistory, HostedHistoryDestination)> {
    if !matches!(state.config.access, Access::Authenticated) {
        return Err(crate::Error::denied());
    }
    let manager = state.config.hosted_history.as_deref().ok_or_else(|| {
        crate::Error::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "hosted_history_unavailable",
        )
    })?;
    Ok((
        manager,
        HostedHistoryDestination {
            repository: context.id("repo")?,
            session: context.session,
        },
    ))
}

fn failure(error: history::Error) -> crate::Error {
    use history::Error as E;
    let (status, code) = match error {
        E::Denied => (StatusCode::FORBIDDEN, "hosted_history_denied"),
        E::Invalid => (StatusCode::BAD_REQUEST, "invalid_history_source"),
        E::Conflict => (StatusCode::CONFLICT, "hosted_history_intent_conflict"),
        E::SourceStale => (StatusCode::NOT_FOUND, "hosted_history_not_known"),
        E::Capacity => (StatusCode::PAYLOAD_TOO_LARGE, "hosted_history_capacity"),
        E::Busy => (StatusCode::CONFLICT, "hosted_history_busy"),
        E::Unknown => (
            StatusCode::SERVICE_UNAVAILABLE,
            "hosted_history_outcome_unknown",
        ),
        _ => (
            StatusCode::SERVICE_UNAVAILABLE,
            "hosted_history_unavailable",
        ),
    };
    crate::Error::new(status, code)
}

async fn capability(
    ExtractState(state): ExtractState<Arc<State>>,
    WriteContext(context): WriteContext,
    query: routes::Input<routes::Empty>,
) -> crate::Result<Response> {
    routes::input(query)?;
    admitted(&state, context)?;
    state.json(&HostedHistoryCapability {
        max_source_bytes: HOSTED_HISTORY_SOURCE_BYTES,
    })
}

async fn upload(
    ExtractState(state): ExtractState<Arc<State>>,
    WriteContext(context): WriteContext,
    query: routes::Input<HostedHistoryUpload>,
    request: axum::extract::Request,
) -> crate::Result<Response> {
    let query = routes::input(query)?;
    let (manager, destination) = admitted(&state, context)?;
    let lengths = request.headers().get_all(header::CONTENT_LENGTH);
    if lengths.iter().count() > 1
        || (lengths.iter().next().is_some()
            && request.headers().contains_key(header::TRANSFER_ENCODING))
    {
        return Err(crate::Error::invalid());
    }
    let declared = lengths
        .iter()
        .next()
        .map(|value| {
            let text = value.to_str().map_err(|_| crate::Error::invalid())?;
            if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(crate::Error::invalid());
            }
            text.parse::<u64>().map_err(|_| crate::Error::invalid())
        })
        .transpose()?;
    let stream = request
        .into_body()
        .into_data_stream()
        .map_err(std::io::Error::other);
    let input = Box::pin(tokio_util::io::StreamReader::new(stream));
    state.json(
        &manager
            .upload(destination, query.harness, input, declared)
            .await
            .map_err(failure)?,
    )
}

macro_rules! queries {
    ($(($handler:ident,$query:ty)),*) => {$(
        async fn $handler(
            ExtractState(state): ExtractState<Arc<State>>,
            WriteContext(context): WriteContext,
            query: routes::Input<$query>,
        ) -> crate::Result<Response> {
            let query = routes::input(query)?;
            let (manager, destination) = admitted(&state, context)?;
            state.json(&manager.$handler(destination, query).await.map_err(failure)?)
        }
    )*};
}

queries!(
    (page, HistoryPreviewQuery),
    (cancel, HistoryPreviewHandle),
    (status, HistoryImportQuery)
);

async fn confirm(
    ExtractState(state): ExtractState<Arc<State>>,
    WriteContext(context): WriteContext,
    query: routes::Input<routes::Empty>,
    body: std::result::Result<Json<HistoryImportCommand>, JsonRejection>,
) -> crate::Result<Response> {
    routes::input(query)?;
    let (manager, destination) = admitted(&state, context)?;
    let Json(command) = body.map_err(|_| crate::Error::invalid())?;
    state.json(
        &manager
            .confirm(destination, command)
            .await
            .map_err(failure)?,
    )
}
