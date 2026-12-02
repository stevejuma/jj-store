//! Transport-owned JSON values. Handler serialization and schemas share these types.
use crate::{Access, BackupStatus, Config, q, reads};
use jj_store_model::RepositoryId;
use jj_store_service::registry::EffectivePermission;
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Serialize, JsonSchema)]
pub(crate) struct Capabilities {
    pub server_connections: bool,
    pub authenticated_agent_execution: bool,
    pub version: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub native_authority: Option<bool>,
    pub installation_directory: bool,
    pub native_profile: &'static str,
    pub authentication: &'static str,
    pub read_api: bool,
    pub browsing_windows: bool,
    pub index_tasks: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub automatic_code_index: Option<bool>,
    pub events: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_events: Option<bool>,
    pub search: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_workspace_links: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_folder_picker: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_repository_management: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_native_repository_creation: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_native_repository_deletion: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_repository_conversion: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_search_management: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_sync_management: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_storage_management: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_capture_management: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_capture_history_import: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_agent_execution: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_settings_management: Option<bool>,
    pub typed_mutations: Vec<String>,
    pub mutation_request_bytes: usize,
    pub conflict_upload_bytes: u64,
    pub conflict_resolution_actions: Vec<String>,
    pub event_limits: EventLimits,
    pub limits: ReadLimits,
    pub log_context: LogContext,
}

#[derive(Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum AccessMode {
    Authenticated,
    LocalTrusted,
}

#[derive(Serialize, JsonSchema)]
pub(crate) struct StorageState {
    pub ready: bool,
}

#[derive(Serialize, JsonSchema)]
pub(crate) struct Bootstrap {
    pub installation_id: Option<String>,
    pub version: u32,
    pub access_mode: AccessMode,
    pub capabilities: Capabilities,
    pub storage: StorageState,
    pub backups: Vec<BackupStatus>,
}

impl From<&Config> for Bootstrap {
    fn from(config: &Config) -> Self {
        let access_mode = match &config.access {
            Access::Authenticated => AccessMode::Authenticated,
            Access::LocalTrusted { .. } => AccessMode::LocalTrusted,
        };
        Self {
            installation_id: config.installation_id.clone(),
            version: 1,
            access_mode,
            capabilities: Capabilities::from(config),
            storage: StorageState {
                ready: config.storage_ready,
            },
            backups: config.backups.snapshot(),
        }
    }
}

#[derive(Serialize, JsonSchema)]
pub(crate) struct RepositorySummary {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<jj_store_model::portable::CodeProfileV1>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub availability: Option<jj_store_service::local_browser::Availability>,
    pub id: RepositoryId,
    pub name: String,
    pub permission: EffectivePermission,
    pub principal: jj_store_model::PrincipalId,
}

#[derive(Serialize, JsonSchema)]
pub(crate) struct RepositoryPage {
    pub version: u32,
    pub generation: u64,
    pub repositories: Vec<RepositorySummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}
#[derive(Serialize, JsonSchema)]
pub(crate) struct EventLimits {
    pub streams: usize,
    pub replay_window: u64,
    pub page: usize,
    pub poll_millis: u128,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_lifetime_millis: Option<u128>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heartbeat_millis: Option<u128>,
}
#[derive(Serialize, JsonSchema)]
pub(crate) struct ReadLimits {
    pub requests: usize,
    pub workers: usize,
    pub deadline_millis: u128,
    pub json_bytes: usize,
    pub page: usize,
    pub index_commits: usize,
    pub inline_index_commits: usize,
    pub file_bytes: u64,
}
#[derive(Serialize, JsonSchema)]
pub(crate) struct LogContext {
    pub at_time_millis: &'static str,
    pub workspace: &'static str,
    pub user_email: &'static str,
}
impl From<&Config> for Capabilities {
    fn from(config: &Config) -> Self {
        Self {
            server_connections: config.local_connections.is_some(),
            authenticated_agent_execution: config.remote_agents.is_some(),
            version: 1,
            application_events: config.registry.as_ref().map(|_| true),
            native_authority: Some(config.native_authority),
            installation_directory: config.directory.is_some(),
            native_profile: reads::NATIVE_PROFILE,
            authentication: match config.access {
                Access::Authenticated => "repository_bearer",
                Access::LocalTrusted { .. } => "local_trusted",
            },
            local_workspace_links: (config.local_workspaces.is_some()
                && matches!(
                    config.access,
                    Access::LocalTrusted {
                        permission: jj_store_service::auth::Permission::Admin,
                        ..
                    }
                ))
            .then_some(true),
            local_folder_picker: (config.local_folder_picker.is_some()
                && matches!(
                    config.access,
                    Access::LocalTrusted {
                        permission: jj_store_service::auth::Permission::Admin,
                        ..
                    }
                ))
            .then_some(true),
            local_search_management: (config.local_search.is_some()
                && matches!(
                    config.access,
                    Access::LocalTrusted {
                        permission: jj_store_service::auth::Permission::Admin,
                        ..
                    }
                ))
            .then_some(true),
            local_storage_management: (config.local_storage.is_some()
                && matches!(
                    config.access,
                    Access::LocalTrusted {
                        permission: jj_store_service::auth::Permission::Admin,
                        ..
                    }
                ))
            .then_some(true),
            local_sync_management: (config.local_sync.is_some()
                && matches!(
                    config.access,
                    Access::LocalTrusted {
                        permission: jj_store_service::auth::Permission::Admin,
                        ..
                    }
                ))
            .then_some(true),
            local_settings_management: (config.local_settings.is_some()
                && matches!(
                    config.access,
                    Access::LocalTrusted {
                        permission: jj_store_service::auth::Permission::Admin,
                        ..
                    }
                ))
            .then_some(true),
            local_capture_history_import: (config
                .local_capture
                .as_ref()
                .is_some_and(|manager| manager.history().is_some())
                && matches!(
                    config.access,
                    Access::LocalTrusted {
                        permission: jj_store_service::auth::Permission::Admin,
                        ..
                    }
                ))
            .then_some(true),
            local_capture_management: (config.local_capture.is_some()
                && matches!(
                    config.access,
                    Access::LocalTrusted {
                        permission: jj_store_service::auth::Permission::Admin,
                        ..
                    }
                ))
            .then_some(true),
            local_agent_execution: (config.local_agents.is_some()
                && matches!(
                    config.access,
                    Access::LocalTrusted {
                        permission: jj_store_service::auth::Permission::Admin,
                        ..
                    }
                ))
            .then_some(true),
            local_repository_management: (config.local_repositories.is_some()
                && matches!(
                    config.access,
                    Access::LocalTrusted {
                        permission: jj_store_service::auth::Permission::Admin,
                        ..
                    }
                ))
            .then_some(true),
            local_repository_conversion: (config
                .local_repositories
                .as_ref()
                .is_some_and(|m| m.conversion())
                && matches!(
                    config.access,
                    Access::LocalTrusted {
                        permission: jj_store_service::auth::Permission::Admin,
                        ..
                    }
                ))
            .then_some(true),
            local_native_repository_creation: (config
                .local_repositories
                .as_ref()
                .is_some_and(|m| m.native_creation())
                && matches!(
                    config.access,
                    Access::LocalTrusted {
                        permission: jj_store_service::auth::Permission::Admin,
                        ..
                    }
                ))
            .then_some(true),
            local_native_repository_deletion: (config.repository_deletion.is_some()
                && matches!(
                    config.access,
                    Access::LocalTrusted {
                        permission: jj_store_service::auth::Permission::Admin,
                        ..
                    }
                ))
            .then_some(true),
            read_api: true,
            browsing_windows: true,
            index_tasks: config.native_authority,
            automatic_code_index: matches!(config.access, Access::LocalTrusted { .. })
                .then_some(true),
            events: config.native_authority,
            search: false,
            typed_mutations: if config.native_authority {
                [
                    "new",
                    "describe",
                    "bookmark_create",
                    "bookmark_move",
                    "bookmark_delete",
                    "reconcile_operations",
                    "abandon",
                    "resolve_conflicts",
                    "edit_file",
                ]
                .map(str::to_owned)
                .to_vec()
            } else {
                vec![]
            },
            mutation_request_bytes: crate::mutations::MAX_REQUEST_BYTES,
            conflict_upload_bytes: if config.native_authority {
                config.uploads.max_file_bytes
            } else {
                0
            },
            conflict_resolution_actions: if config.native_authority {
                ["select_term", "delete", "uploaded_file"]
                    .map(str::to_owned)
                    .to_vec()
            } else {
                vec![]
            },
            event_limits: EventLimits {
                streams: config.event_concurrency,
                replay_window: config.events.replay_window,
                page: config.events.page_size,
                poll_millis: config.events.poll_interval.as_millis(),
                stream_lifetime_millis: Some(config.event_lifetime.as_millis()),
                heartbeat_millis: Some(15_000),
            },
            limits: ReadLimits {
                requests: config.concurrency,
                workers: config.workers,
                deadline_millis: config.timeout.as_millis(),
                json_bytes: config.max_json_bytes,
                page: config.graph.max_page,
                index_commits: config.graph.max_index_commits,
                inline_index_commits: config.graph.max_inline_rebuild_commits,
                file_bytes: config.content.max_blob_bytes,
            },
            log_context: LogContext {
                at_time_millis: "required",
                workspace: "explicit when needed",
                user_email: "explicit for identity-relative expressions",
            },
        }
    }
}
#[derive(Serialize, JsonSchema)]
pub(crate) struct OperationDetail {
    pub operation: q::content::Object,
    pub view: q::content::Object,
}
#[derive(Serialize, JsonSchema)]
pub(crate) struct CommitDetail {
    pub object: q::content::Object,
    pub commit: q::Commit,
}
#[derive(Serialize, JsonSchema)]
pub(crate) struct ErrorBody {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diagnostic: Option<q::language::Diagnostic>,
    pub version: u32,
    pub code: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<Box<reads::ReadSnapshot>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_snapshot: Option<Box<jj_store_service::local_browser::code::Snapshot>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heads: Option<Box<reads::HeadSnapshot>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_status: Option<Box<jj_store_tantivy::paging::Status>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bootstrap_snapshots_the_current_backup_worker_status() {
        let statuses = crate::BackupStatuses::new(vec![BackupStatus {
            target: "r2".into(),
            driver: "wal-copy".into(),
            transfer: crate::BackupTransfer {
                state: "idle".into(),
                completed_objects: 0,
                total_objects: None,
                completed_bytes: 0,
                total_bytes: None,
            },
            last_verified_restore_point: None,
        }]);
        assert!(!statuses.is_empty());
        let config = Config {
            backups: statuses.clone(),
            ..Config::default()
        };
        assert_eq!(Bootstrap::from(&config).backups[0].transfer.state, "idle");

        statuses.update("r2", |status| {
            status.transfer.state = "verified".into();
            status.transfer.completed_objects = 17;
            status.transfer.total_objects = Some(17);
        });
        let current = Bootstrap::from(&config);
        assert_eq!(current.backups[0].transfer.state, "verified");
        assert_eq!(current.backups[0].transfer.completed_objects, 17);
        assert_eq!(current.backups[0].transfer.total_objects, Some(17));
    }
}
