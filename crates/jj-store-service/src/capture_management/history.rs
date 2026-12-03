//! Installation-local history browser. All source and preview selectors are opaque.
use super::*;
use jj_store_model::RepositoryId;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HistoryHarness {
    Codex,
    Cursor,
    OpenCode,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HistorySettings {
    pub enabled: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HistorySourceQuery {
    pub harness: HistoryHarness,
    #[schemars(length(min = 32, max = 32), regex(pattern = "^[0-9a-f]{32}$"))]
    pub cursor: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HistorySource {
    #[schemars(length(min = 32, max = 32), regex(pattern = "^[0-9a-f]{32}$"))]
    pub selector: String,
    pub repository: RepositoryId,
    #[schemars(length(max = 256))]
    pub title: String,
    pub updated_at_millis: Option<i64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HistorySourcePage {
    #[schemars(length(max = 128))]
    pub sources: Vec<HistorySource>,
    #[schemars(length(min = 32, max = 32), regex(pattern = "^[0-9a-f]{32}$"))]
    pub next: Option<String>,
    pub limited: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HistoryPreviewStart {
    #[schemars(length(min = 32, max = 32), regex(pattern = "^[0-9a-f]{32}$"))]
    pub source: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HistoryPreviewHandle {
    #[schemars(length(min = 32, max = 32), regex(pattern = "^[0-9a-f]{32}$"))]
    pub preview: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HistoryPreviewQuery {
    #[schemars(length(min = 32, max = 32), regex(pattern = "^[0-9a-f]{32}$"))]
    pub preview: String,
    #[schemars(range(max = 256))]
    pub offset: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HistoryEntryKind {
    User,
    Assistant,
    Tool,
    Omission,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HistoryEntry {
    pub kind: HistoryEntryKind,
    #[schemars(length(max = 65536))]
    pub text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HistoryPreviewPage {
    pub preview: String,
    pub repository: RepositoryId,
    #[schemars(range(max = 256))]
    pub offset: usize,
    #[schemars(length(max = 64))]
    pub entries: Vec<HistoryEntry>,
    pub next: Option<usize>,
    pub reading: bool,
    pub ready_to_import: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HistoryImportCommand {
    pub request_id: RequestId,
    #[schemars(length(min = 32, max = 32), regex(pattern = "^[0-9a-f]{32}$"))]
    pub preview: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HistoryImportPhase {
    Accepted,
    Withheld,
    Completed,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HistoryImportStatus {
    pub request_id: RequestId,
    pub repository: RepositoryId,
    pub phase: HistoryImportPhase,
    pub session: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HistoryImportQuery {
    pub request_id: RequestId,
}

#[async_trait::async_trait]
pub trait CaptureHistory: Send + Sync {
    async fn settings(&self, actor: PrincipalId) -> Result<HistorySettings, Error>;
    async fn set_settings(
        &self,
        actor: PrincipalId,
        settings: HistorySettings,
    ) -> Result<HistorySettings, Error>;
    async fn discover(
        &self,
        actor: PrincipalId,
        query: HistorySourceQuery,
    ) -> Result<HistorySourcePage, Error>;
    async fn start(
        &self,
        actor: PrincipalId,
        command: HistoryPreviewStart,
    ) -> Result<HistoryPreviewHandle, Error>;
    async fn page(
        &self,
        actor: PrincipalId,
        query: HistoryPreviewQuery,
    ) -> Result<HistoryPreviewPage, Error>;
    async fn cancel(
        &self,
        actor: PrincipalId,
        command: HistoryPreviewHandle,
    ) -> Result<HistorySettings, Error>;
    async fn submit(
        &self,
        actor: PrincipalId,
        command: HistoryImportCommand,
    ) -> Result<HistoryImportStatus, Error>;
    async fn inspect(
        &self,
        actor: PrincipalId,
        query: HistoryImportQuery,
    ) -> Result<HistoryImportStatus, Error>;
}

/// Bounded binary ingress for one user-selected file.
pub const HOSTED_HISTORY_SOURCE_BYTES: u64 = 64 * 1024 * 1024;
pub const OPENCODE_HISTORY_EXPORT: &str = "jj-store-opencode-session-v1";

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HostedHistoryCapability {
    pub max_source_bytes: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HostedHistoryUpload {
    pub harness: HistoryHarness,
}

/// Repository and current request authority are resolved by the transport.
pub struct HostedHistoryDestination {
    pub repository: RepositoryId,
    pub session: Arc<crate::native::NativeSession>,
}
pub type HostedHistoryReader = std::pin::Pin<Box<dyn tokio::io::AsyncRead + Send>>;

#[async_trait::async_trait]
pub trait HostedHistory: Send + Sync {
    async fn upload(
        &self,
        destination: HostedHistoryDestination,
        harness: HistoryHarness,
        reader: HostedHistoryReader,
        declared: Option<u64>,
    ) -> Result<HistoryPreviewHandle, Error>;
    async fn page(
        &self,
        destination: HostedHistoryDestination,
        query: HistoryPreviewQuery,
    ) -> Result<HistoryPreviewPage, Error>;
    async fn cancel(
        &self,
        destination: HostedHistoryDestination,
        query: HistoryPreviewHandle,
    ) -> Result<HistorySettings, Error>;
    async fn confirm(
        &self,
        destination: HostedHistoryDestination,
        command: HistoryImportCommand,
    ) -> Result<HistoryImportStatus, Error>;
    async fn status(
        &self,
        destination: HostedHistoryDestination,
        query: HistoryImportQuery,
    ) -> Result<HistoryImportStatus, Error>;
}
