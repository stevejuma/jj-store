use super::*;
use capture::*;

macro_rules! history_routes {
    ($register:ident) => {
        $register! {
            (get, settings, "/local/capture/history/settings", "local_capture_history_settings", routes::Empty, routes::Empty, HistorySettings),
            (post, set_settings, "/local/capture/history/settings", "local_capture_history_set_settings", routes::Empty, HistorySettings, HistorySettings),
            (get, discover, "/local/capture/history/sources", "local_capture_history_sources", HistorySourceQuery, routes::Empty, HistorySourcePage),
            (post, start, "/local/capture/history/preview", "local_capture_history_start", routes::Empty, HistoryPreviewStart, HistoryPreviewHandle),
            (get, page, "/local/capture/history/preview", "local_capture_history_preview", HistoryPreviewQuery, routes::Empty, HistoryPreviewPage),
            (post, cancel, "/local/capture/history/preview/cancel", "local_capture_history_cancel", routes::Empty, HistoryPreviewHandle, HistorySettings),
            (post, submit, "/local/capture/history/imports", "local_capture_history_submit", routes::Empty, HistoryImportCommand, HistoryImportStatus),
            (get, inspect, "/local/capture/history/imports", "local_capture_history_status", HistoryImportQuery, routes::Empty, HistoryImportStatus)
        }
    };
}

pub(super) fn router() -> Router<Arc<State>> {
    macro_rules! register {
        ($(($method:ident,$handler:ident,$path:literal,$id:literal,$query:ty,$body:ty,$response:ty)),*) => {
            Router::new()$(.route($path,$method($handler).layer(DefaultBodyLimit::max(4096))))*
        };
    }
    history_routes!(register)
}

pub(super) fn document(document: &mut crate::contract::Document) {
    macro_rules! register {
        ($(($method:ident,$handler:ident,$path:literal,$id:literal,$query:ty,$body:ty,$response:ty)),*) => {
            $(document.local_endpoint::<$query,$response>(stringify!($method),$path,$id);
            if stringify!($method)=="post" { document.body::<$body>(&format!("/v1{}",$path),"post"); })*
        };
    }
    history_routes!(register);
}

fn admitted(state: &State) -> crate::Result<(&dyn CaptureHistory, m::PrincipalId)> {
    let (manager, actor) = super::manager(state)?;
    Ok((
        manager.history().ok_or_else(crate::Error::unavailable)?,
        actor,
    ))
}

async fn settings(
    ExtractState(state): ExtractState<Arc<State>>,
    query: routes::Input<routes::Empty>,
) -> crate::Result<Response> {
    routes::input(query)?;
    let (manager, actor) = admitted(&state)?;
    state.json(&manager.settings(actor).await.map_err(failure)?)
}

macro_rules! query_handlers {
    ($(($handler:ident,$query:ty)),*) => {$(
        async fn $handler(
            ExtractState(state): ExtractState<Arc<State>>,
            query: routes::Input<$query>,
        ) -> crate::Result<Response> {
            let query = routes::input(query)?;
            let (manager, actor) = admitted(&state)?;
            state.json(&manager.$handler(actor, query).await.map_err(failure)?)
        }
    )*};
}
query_handlers!(
    (discover, HistorySourceQuery),
    (page, HistoryPreviewQuery),
    (inspect, HistoryImportQuery)
);

macro_rules! command_handlers {
    ($(($handler:ident,$command:ty)),*) => {$(
        async fn $handler(
            ExtractState(state): ExtractState<Arc<State>>,
            query: routes::Input<routes::Empty>,
            body: std::result::Result<Json<$command>, JsonRejection>,
        ) -> crate::Result<Response> {
            routes::input(query)?;
            let (manager, actor) = admitted(&state)?;
            let Json(command) = body.map_err(|error| {
                if error.status() == StatusCode::PAYLOAD_TOO_LARGE {
                    crate::Error::limit()
                } else {
                    crate::Error::invalid()
                }
            })?;
            state.json(&manager.$handler(actor, command).await.map_err(failure)?)
        }
    )*};
}
command_handlers!(
    (set_settings, HistorySettings),
    (start, HistoryPreviewStart),
    (cancel, HistoryPreviewHandle),
    (submit, HistoryImportCommand)
);
