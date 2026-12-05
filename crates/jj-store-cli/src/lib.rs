//! Custom JJ command and authenticated remote native workspace integration.
#![forbid(unsafe_code)]
pub mod agent_capture;
mod agent_capture_files;
pub mod agent_commands;
pub mod agent_hook;
pub mod agent_integrations;
mod agent_probe;
mod agent_provenance_journal;
pub mod agent_publication;
mod agent_removal;
pub mod agent_sanitization;
pub mod agent_setup;
mod agent_setup_files;
mod agent_setup_templates;
pub mod attachment;
pub mod binding;
pub mod commands;
mod conversation_metadata;
pub mod credentials;
mod folder_picker;
pub mod git_bridge;
pub mod initialization;
pub mod local_agent_publication;
pub mod local_browser;
pub mod migration;
pub mod presentation;
pub mod remote;
mod replication_endpoint;
pub mod review_commands;
mod review_presentation;
pub mod server_commands;
pub mod server_desktop;
mod server_healthcheck;
mod server_process;
pub mod stack_commands;
mod state_lease;
mod store_commands;
pub mod sync_commands;

pub mod identity_commands;
pub mod token_commands;
mod token_journal;

mod local_diagnostics;
pub mod work_commands;

pub mod agent_workspace;
pub mod workspace_management;

pub mod workflow_commands;
pub mod workflow_host;
mod workflow_source;
