use crate::{
    binding::Connection,
    commands::{Format, error},
    credentials, presentation,
};
use clap::{Args, Subcommand, ValueEnum};
use jj_cli::{cli_util::CommandHelper, command_error::CommandError, ui::Ui};
use jj_store_model::{RepositoryId, RequestId};
use jj_store_service::capture_management::*;
use serde::de::DeserializeOwned;
use std::{io::Write as _, path::PathBuf, time::Duration};
use tokio::io::AsyncReadExt as _;

const PREVIEW_CANCEL_TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Clone, Debug, Args)]
pub struct HistoryArgs {
    #[command(subcommand)]
    command: HistoryCommand,
}

#[derive(Clone, Debug, Args)]
struct Target {
    /// Hosted JJ Store HTTPS origin.
    #[arg(long)]
    server: String,
    /// Full destination repository identity.
    #[arg(long = "repo", id = "hosted-repository", value_name = "REPOSITORY")]
    repository: RepositoryId,
    /// Optional trusted CA certificate for this endpoint.
    #[arg(long)]
    ca_certificate: Option<PathBuf>,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum Harness {
    Codex,
    Cursor,
    Opencode,
}
impl Harness {
    fn wire(self) -> &'static str {
        match self {
            Self::Codex => "codex",
            Self::Cursor => "cursor",
            Self::Opencode => "open_code",
        }
    }
}

#[derive(Clone, Debug, Subcommand)]
enum HistoryCommand {
    /// Upload one selected source file and display its sanitized preview.
    Preview {
        #[command(flatten)]
        target: Target,
        /// Source format.
        #[arg(long, value_enum)]
        harness: Harness,
        /// File to send to the selected server.
        #[arg(long)]
        file: PathBuf,
    },
    /// Confirm a preview or retry a previously accepted request.
    Import {
        #[command(flatten)]
        target: Target,
        /// Original caller-generated, nonzero request identity.
        #[arg(long)]
        request_id: RequestId,
        /// Exact preview identity. Omit only when retrying an accepted request.
        #[arg(long)]
        preview: Option<String>,
    },
    /// Inspect one original import request without replaying it.
    Status {
        #[command(flatten)]
        target: Target,
        /// Original request identity.
        #[arg(long)]
        request_id: RequestId,
    },
    /// Read one OpenCode session and write a private portable JSONL export.
    ExportOpencode {
        /// Local OpenCode SQLite database.
        #[arg(long)]
        database: PathBuf,
        /// Exact OpenCode session ID.
        #[arg(long)]
        session: String,
        /// New file to create for the export.
        #[arg(long)]
        output: PathBuf,
    },
}

struct Client {
    http: reqwest::Client,
    connection: Connection,
    token: jj_store_service::auth::BearerToken,
}
impl Client {
    fn open(target: &Target) -> Result<Self, CommandError> {
        let connection = Connection::new(
            &target.server,
            target.repository,
            false,
            target.ca_certificate.clone(),
        )
        .map_err(error)?;
        let token = credentials::resolve(&connection).map_err(error)?;
        let mut http = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(40));
        if let Some(path) = &connection.ca_certificate {
            let bytes = crate::binding::bounded_read(path, 1024 * 1024).map_err(error)?;
            http =
                http.add_root_certificate(reqwest::Certificate::from_pem(&bytes).map_err(error)?);
        }
        Ok(Self {
            http: http.build().map_err(error)?,
            connection,
            token,
        })
    }

    fn request(&self, method: reqwest::Method, suffix: &str) -> reqwest::RequestBuilder {
        self.http
            .request(
                method,
                format!(
                    "{}/v1/repos/{}/agent/history-imports{suffix}",
                    self.connection.endpoint.trim_end_matches('/'),
                    self.connection.repository
                ),
            )
            .header("x-jj-store-protocol", "1")
            .bearer_auth(self.token.expose().as_str())
    }

    async fn send<T: DeserializeOwned>(
        &self,
        request: reqwest::RequestBuilder,
    ) -> Result<T, CommandError> {
        let mut response = request
            .send()
            .await
            .map_err(|_| error("history request could not be completed"))?;
        if !response.status().is_success() {
            return Err(error(format!(
                "history request rejected (HTTP {})",
                response.status().as_u16()
            )));
        }
        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(error)? {
            if body.len() + chunk.len() > 3 * 1024 * 1024 {
                return Err(error("history response exceeds limit"));
            }
            body.extend_from_slice(&chunk);
        }
        serde_json::from_slice(&body).map_err(error)
    }

    async fn cancel_preview(&self, handle: &HistoryPreviewHandle) {
        let _: Result<HistorySettings, CommandError> = self
            .send(
                self.request(reqwest::Method::POST, "/preview/cancel")
                    .timeout(PREVIEW_CANCEL_TIMEOUT)
                    .query(handle),
            )
            .await;
    }
}

async fn preview_entries(
    client: &Client,
    repository: &RepositoryId,
    handle: &HistoryPreviewHandle,
    timeout: Duration,
) -> Result<Vec<HistoryEntry>, CommandError> {
    let result = preview_entries_inner(client, repository, handle, timeout).await;
    if result.is_err() {
        client.cancel_preview(handle).await;
    }
    result
}

async fn preview_entries_inner(
    client: &Client,
    repository: &RepositoryId,
    handle: &HistoryPreviewHandle,
    timeout: Duration,
) -> Result<Vec<HistoryEntry>, CommandError> {
    let expires = tokio::time::Instant::now() + timeout;
    let mut offset = 0;
    let mut entries = Vec::new();
    loop {
        let mut page: HistoryPreviewPage =
            client
                .send(client.request(reqwest::Method::GET, "/preview").query(
                    &HistoryPreviewQuery {
                        preview: handle.preview.clone(),
                        offset,
                    },
                ))
                .await?;
        if page.reading
            && &page.repository == repository
            && page.preview == handle.preview
            && page.offset == 0
            && offset == 0
        {
            if tokio::time::Instant::now() >= expires {
                return Err(error("history preview did not finish before the deadline"));
            }
            tokio::time::sleep(Duration::from_millis(300)).await;
            continue;
        }
        if &page.repository != repository
            || page.preview != handle.preview
            || page.offset != offset
            || page.entries.is_empty()
            || entries.len() + page.entries.len() > 256
        {
            return Err(error("history preview identity or bounds changed"));
        }
        entries.append(&mut page.entries);
        match page.next {
            Some(next) if next == entries.len() => offset = next,
            None if page.ready_to_import => return Ok(entries),
            _ => return Err(error("history preview is incomplete")),
        }
    }
}

pub(super) async fn run(
    ui: &mut Ui,
    helper: &CommandHelper,
    format: Format,
    args: &HistoryArgs,
) -> Result<(), CommandError> {
    use reqwest::Method;
    match &args.command {
        HistoryCommand::Preview {
            target,
            harness,
            file,
        } => {
            let client = Client::open(target)?;
            let capability: HostedHistoryCapability = client
                .send(client.request(Method::GET, "/capability"))
                .await?;
            let (file, _) =
                lapis_ai_capture::source_file::open_regular(&helper.cwd().join(file), None)
                    .map_err(error)?;
            let file = tokio::fs::File::from_std(file);
            let metadata = file.metadata().await.map_err(error)?;
            if !metadata.is_file()
                || metadata.len() == 0
                || metadata.len() > capability.max_source_bytes.min(HOSTED_HISTORY_SOURCE_BYTES)
            {
                return Err(error(
                    "source must be a regular, nonempty file within the upload limit",
                ));
            }
            let stream =
                futures::stream::try_unfold(file.take(metadata.len() + 1), |mut file| async {
                    let mut buffer = vec![0; 64 * 1024];
                    let count = file.read(&mut buffer).await?;
                    buffer.truncate(count);
                    Ok::<_, std::io::Error>((count > 0).then_some((buffer, file)))
                });
            let handle: HistoryPreviewHandle = client
                .send(
                    client
                        .request(Method::POST, "/preview")
                        .query(&[("harness", harness.wire())])
                        .header("content-type", "application/octet-stream")
                        .header("content-length", metadata.len())
                        .body(reqwest::Body::wrap_stream(stream)),
                )
                .await?;
            let entries = preview_entries(
                &client,
                &target.repository,
                &handle,
                Duration::from_secs(180),
            )
            .await?;
            let mut text = format!(
                "Destination {} at {}\nPreview {}\n",
                target.repository, client.connection.endpoint, handle.preview
            );
            for entry in &entries {
                let clean: String = entry
                    .text
                    .chars()
                    .filter(|c| *c == '\n' || !c.is_control())
                    .collect();
                text.push_str(&format!("\n{:?}\n{clean}\n", entry.kind));
            }
            let output = serde_json::json!({"server":client.connection.endpoint,
                "repository":target.repository,"preview":handle.preview,"entries":entries});
            presentation::result(ui, helper, format, &output, &text)
        }
        HistoryCommand::Import {
            target,
            request_id,
            preview,
        } => {
            let client = Client::open(target)?;
            let result: HistoryImportStatus = client.send(client.request(Method::POST, "")
                .json(&HistoryImportCommand { request_id: *request_id, preview: preview.clone() }))
                .await.map_err(|_| error(format!(
                    "Import outcome unconfirmed. Retain request {request_id} and inspect its status before retrying"
                )))?;
            output_status(ui, helper, format, target, *request_id, result)
        }
        HistoryCommand::Status { target, request_id } => {
            let client = Client::open(target)?;
            let result: HistoryImportStatus = client
                .send(client.request(Method::GET, "").query(&HistoryImportQuery {
                    request_id: *request_id,
                }))
                .await?;
            output_status(ui, helper, format, target, *request_id, result)
        }
        HistoryCommand::ExportOpencode {
            database,
            session,
            output,
        } => {
            export(
                &helper.cwd().join(database),
                session,
                &helper.cwd().join(output),
            )?;
            presentation::result(
                ui,
                helper,
                format,
                &serde_json::json!({"exported":true}),
                "Exported one OpenCode session.\n",
            )
        }
    }
}

fn output_status(
    ui: &mut Ui,
    helper: &CommandHelper,
    format: Format,
    target: &Target,
    request_id: RequestId,
    result: HistoryImportStatus,
) -> Result<(), CommandError> {
    if result.repository != target.repository
        || result.request_id != request_id
        || (result.phase == HistoryImportPhase::Completed) != result.session.is_some()
    {
        return Err(error("history receipt identity or phase changed"));
    }
    let text = match &result.session {
        Some(session) => format!(
            "Imported session {session} into {} (request {request_id}).\n",
            target.repository
        ),
        None => format!("Import {:?} (request {request_id}).\n", result.phase),
    };
    let value = serde_json::to_value(&result).map_err(error)?;
    presentation::result(ui, helper, format, &value, &text)
}

fn export(
    database: &std::path::Path,
    session: &str,
    output: &std::path::Path,
) -> Result<(), CommandError> {
    use lapis_ai_capture::sessions::OpenCodeDatabase;
    let mut snapshot = OpenCodeDatabase::open(database)
        .and_then(|db| db.snapshot(session))
        .map_err(error)?;
    let parent = output
        .parent()
        .ok_or_else(|| error("missing export parent"))?;
    let mut file = tempfile::NamedTempFile::new_in(parent).map_err(error)?;
    let mut total = 0u64;
    let mut write = |record: serde_json::Value| -> Result<(), CommandError> {
        let bytes = serde_json::to_vec(&record).map_err(error)?;
        total += bytes.len() as u64 + 1;
        if bytes.len() + 1 > 4 * 1024 * 1024 || total > HOSTED_HISTORY_SOURCE_BYTES {
            return Err(error("OpenCode session exceeds export limits"));
        }
        file.write_all(&bytes)
            .and_then(|()| file.write_all(b"\n"))
            .map_err(error)
    };
    write(serde_json::json!({"format":OPENCODE_HISTORY_EXPORT}))?;
    loop {
        let page = snapshot.next(16, &|| Ok(())).map_err(error)?;
        for message in page.messages {
            let role = &message["info"]["role"];
            if matches!(role.as_str(), Some("user" | "assistant")) {
                write(serde_json::json!({"role":role,"parts":message["parts"]}))?;
            }
        }
        if page.complete {
            break;
        }
    }
    file.as_file().sync_all().map_err(error)?;
    file.persist_noclobber(output).map_err(error)?;
    Ok(())
}

#[cfg(test)]
mod tests;
