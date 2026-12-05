//! Standalone command presentation shares the native client's terminal policy.
use crate::{
    binding::{Connection, canonical_endpoint},
    commands::Format,
    credentials, presentation,
};
use clap::{CommandFactory as _, Parser, Subcommand};
use jj_cli::ui::Ui;
use jj_lib::config::{ConfigLayer, ConfigSource, StackedConfig};
use jj_store_jj::operation_stores::AuthorityResult;
use jj_store_model::{PrincipalId, RepositoryId, TokenId};
use jj_store_server::{config::Config, policy::PolicyFile, process};
use serde_json::json;
use std::{io::Write as _, net::SocketAddr, path::PathBuf};

#[derive(Debug, Parser)]
#[command(version=env!("CARGO_PKG_VERSION"),name="jj-store",disable_help_subcommand=true,about="Serve persistent local native JJ repositories",long_about=include_str!("../help/server.md"))]
pub struct ServerCli {
    #[arg(long,global=true,value_enum,default_value_t=Format::Text)]
    pub format: Format,
    #[arg(long, global = true)]
    pub no_pager: bool,
    #[arg(long,global=true,value_parser=["auto","always","never"],default_value="auto")]
    pub color: String,
    #[command(subcommand)]
    pub command: Option<ServerCommand>,
}
#[derive(Debug, Subcommand)]
pub enum ServerCommand {
    /// Observe committed events and execute explicitly configured workflow actions.
    WorkflowHost(crate::workflow_host::Args),
    /// Read, generate and rename retained conversation metadata on a local service
    ConversationMetadata(crate::conversation_metadata::MetadataArgs),
    /// Run local Stacks actions directly in an ordinary JJ workspace
    Stack(crate::stack_commands::StackArgs),
    /// Create a new private local installation with managed RustFS storage
    Init {
        /// Create the LocalTrusted device profile
        #[arg(long, conflicts_with = "hosted")]
        local: bool,
        /// Create an authenticated installation for external HTTPS termination
        #[arg(long, conflicts_with = "local")]
        hosted: bool,
        /// New private installation directory
        #[arg(long)]
        state_dir: PathBuf,
        /// Exact paired embedded RustFS executable
        #[arg(long)]
        rustfs_executable: Option<PathBuf>,
        /// Native embedded storage (default), or existing Git-backed JJ folders only
        #[arg(long, value_parser = ["native", "filesystem"], default_value = "native")]
        storage: String,
        /// Public HTTPS origin for an authenticated hosted installation
        #[arg(long, requires = "hosted")]
        public_url: Option<String>,
        /// Private application listener behind the reverse proxy
        #[arg(long, default_value = "0.0.0.0:8080")]
        bind: SocketAddr,
        /// Built browser bundle served by a hosted installation
        #[arg(long, requires = "hosted")]
        web_root: Option<PathBuf>,
    },
    /// Initialize when empty, then serve the first-party hosted container profile
    ServeHosted {
        /// Persistent private installation directory
        #[arg(long, default_value = "/data/jj-store")]
        state_dir: PathBuf,
        /// Defaults to JJ_STORE_PUBLIC_URL and is required for first initialization
        #[arg(long)]
        public_url: Option<String>,
        /// Private application listener behind the reverse proxy
        #[arg(long, default_value = "0.0.0.0:8080")]
        bind: SocketAddr,
        /// Exact paired embedded RustFS executable; defaults to the sibling binary
        #[arg(long)]
        rustfs_executable: Option<PathBuf>,
        /// Built browser and Help bundle
        #[arg(long, default_value = "/usr/share/jj-store/web")]
        web_root: PathBuf,
    },
    /// Probe the private hosted listener for the container runtime.
    #[command(hide = true)]
    Healthcheck {
        /// Hosted server configuration retained on the persistent volume.
        #[arg(long, default_value = "/data/jj-store/server.toml")]
        config: PathBuf,
    },
    /// Create or restore one verified repository point while the service is offline
    Backup {
        #[command(subcommand)]
        command: BackupCommand,
    },
    /// List, grant, revoke and recover repository token requests
    #[command(long_about=include_str!("../help/tokens.md"))]
    Token(crate::token_commands::TokenArgs),
    /// Administer installation-owned profile identities
    Identity(crate::identity_commands::IdentityArgs),
    /// Verify repository authority and update LocalTrusted discovery metadata
    Repository {
        #[command(subcommand)]
        command: RepositoryCommand,
    },
    /// Initialize installation-owned discovery metadata for authenticated serving
    Registry {
        #[command(subcommand)]
        command: RegistryCommand,
    },
    /// Run the configured service in the foreground
    #[command(long_about=include_str!("../help/server-run.md"))]
    Run {
        #[arg(long)]
        config: PathBuf,
        /// Require a literal loopback bind address
        #[arg(long)]
        loopback_only: bool,
        /// Optional execution-host configuration, kept outside repository checkouts.
        #[arg(long)]
        workflow_host: Option<PathBuf>,
        #[command(flatten)]
        desktop: crate::server_desktop::DesktopOptions,
    },
    /// Print or validate configuration
    #[command(long_about=include_str!("../help/server-config.md"))]
    Config {
        #[command(subcommand)]
        command: ConfigCommand,
    },
    /// Check current repository metadata and authorization
    #[command(long_about=include_str!("../help/server-doctor.md"))]
    Doctor {
        #[arg(long)]
        config: PathBuf,
        #[arg(long)]
        repo_id: RepositoryId,
    },
    /// Administer the local repository-creation policy
    #[command(long_about=include_str!("../help/server-operator.md"))]
    Operator {
        #[command(subcommand)]
        command: OperatorCommand,
    },
    /// Print version and build information
    Version,
    /// Generate shell completions
    Completion { shell: clap_complete::Shell },
    /// Read command help and keyword guides
    Help {
        command: Vec<String>,
        #[arg(short='k',long,conflicts_with="command",value_parser=["commands","config","credentials","pagination"])]
        keyword: Option<String>,
    },
}
#[derive(Debug, Subcommand)]
pub enum RepositoryCommand {
    /// Register a verified repository in the local installation catalog
    Register {
        #[arg(long)]
        config: PathBuf,
        #[arg(long)]
        repo_id: RepositoryId,
        #[arg(long)]
        name: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum BackupCommand {
    /// Create one verified restore point from the configured native primary
    Create {
        #[arg(long)]
        config: PathBuf,
        /// Configured verified backup target name
        #[arg(long, default_value = "r2")]
        target: String,
        /// Repository identity to capture
        #[arg(long)]
        repo_id: RepositoryId,
    },
    /// Restore the latest verified point into the configured embedded RustFS store
    Restore {
        #[arg(long)]
        config: PathBuf,
        /// Configured verified backup target name
        #[arg(long, default_value = "r2")]
        target: String,
        /// Repository identity to restore
        #[arg(long)]
        repo_id: RepositoryId,
    },
}
#[derive(Debug, Subcommand)]
pub enum RegistryCommand {
    /// Create a private empty installation registry
    Init {
        #[arg(long)]
        state_dir: PathBuf,
    },
}
#[derive(Debug, Subcommand)]
pub enum ConfigCommand {
    /// Print an example configuration
    Example,
    /// Validate syntax, boundaries and resource limits without contacting storage
    Check {
        #[arg(long)]
        config: PathBuf,
    },
}
#[derive(Debug, Subcommand)]
pub enum OperatorCommand {
    /// Initialize a creation policy and provision its credential
    Init {
        #[arg(long)]
        policy: PathBuf,
        #[arg(long)]
        endpoint: String,
        #[arg(long)]
        insecure_loopback: bool,
        #[arg(long)]
        principal: PrincipalId,
        #[arg(long, value_enum, default_value = "create-repository")]
        permission: OperatorPermission,
    },
    /// Add a selected operator credential to an existing policy
    Grant {
        #[arg(long)]
        policy: PathBuf,
        #[arg(long)]
        endpoint: String,
        #[arg(long)]
        insecure_loopback: bool,
        #[arg(long)]
        principal: PrincipalId,
        #[arg(long, value_enum, default_value = "create-repository")]
        permission: OperatorPermission,
    },
    /// List public operator grant metadata
    List {
        #[arg(long)]
        policy: PathBuf,
    },
    /// Revoke one operator credential
    Revoke {
        #[arg(long)]
        policy: PathBuf,
        #[arg(long)]
        token_id: TokenId,
    },
}
#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum OperatorPermission {
    Admin,
    CreateRepository,
    ManageIdentities,
    ManageAgents,
    ManageConfiguration,
}
impl From<OperatorPermission> for jj_store_service::auth::Permission {
    fn from(value: OperatorPermission) -> Self {
        match value {
            OperatorPermission::Admin => Self::Admin,
            OperatorPermission::CreateRepository => Self::CreateRepository,
            OperatorPermission::ManageIdentities => Self::ManageIdentities,
            OperatorPermission::ManageAgents => Self::ManageAgents,
            OperatorPermission::ManageConfiguration => Self::ManageConfiguration,
        }
    }
}
fn ui(color: &str) -> AuthorityResult<Ui> {
    let mut config = StackedConfig::empty();
    for layer in jj_cli::config::default_config_layers() {
        config.add_layer(layer);
    }
    let color = if color == "auto" && std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty()) {
        "never"
    } else {
        color
    };
    config.add_layer(ConfigLayer::parse(
        ConfigSource::CommandArg,
        &format!("ui.color = '{color}'"),
    )?);
    Ui::with_config(&config).map_err(|_| "terminal configuration failed".into())
}
pub fn main() -> u8 {
    let args: Vec<_> = std::env::args_os().collect();
    let parsed = ServerCli::try_parse_from(&args);
    let cli = match parsed {
        Ok(cli) => cli,
        Err(error) => {
            if error.kind() == clap::error::ErrorKind::DisplayVersion {
                let _ = error.print();
                return 0;
            }
            if error.kind() == clap::error::ErrorKind::DisplayHelp {
                let probe: Vec<_> = args
                    .iter()
                    .filter(|a| *a != "-h" && *a != "--help")
                    .cloned()
                    .collect();
                let matches = ServerCli::command()
                    .ignore_errors(true)
                    .try_get_matches_from(probe)
                    .ok();
                let color = matches
                    .as_ref()
                    .and_then(|m| m.get_one::<String>("color"))
                    .map(String::as_str)
                    .unwrap_or("auto");
                let no_pager = matches
                    .as_ref()
                    .and_then(|m| m.get_one::<bool>("no_pager"))
                    .copied()
                    .unwrap_or(false);
                if let Ok(ui) = ui(color) {
                    let raw = if ui.color() {
                        error.render().ansi().to_string()
                    } else {
                        error.render().to_string()
                    };
                    return if page(&ui, &presentation::markdown(&raw, ui.color()), no_pager).is_ok()
                    {
                        0
                    } else {
                        1
                    };
                }
            }
            let _ = error.print();
            eprintln!("Hint: Use 'jj-store help -k commands'.");
            return 2;
        }
    };
    let stack_command = matches!(&cli.command, Some(ServerCommand::Stack(_)));
    let result = (|| -> AuthorityResult<()> {
        let ui = ui(&cli.color)?;
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()?;
        runtime.block_on(run(&ui, cli))
    })();
    match result {
        Ok(()) => 0,
        Err(error) => {
            if stack_command {
                eprintln!(
                    "Error: {error}\nHint: Use 'jj-store stack status --no-snapshot' and 'jj-store help stack'."
                );
                crate::stack_commands::error_code(&error)
            } else {
                eprintln!(
                    "Error: {error}\nHint: Use 'jj-store help -k config'; verify paths, credentials and the selected repository."
                );
                1
            }
        }
    }
}
pub(crate) fn emit(
    ui: &Ui,
    format: Format,
    no_pager: bool,
    value: serde_json::Value,
    text: &str,
) -> AuthorityResult<()> {
    if format == Format::Json {
        writeln!(ui.stdout(), "{value}")?;
    } else {
        page(ui, text, no_pager)?;
    }
    Ok(())
}
pub(crate) fn help(ui: &Ui, no_pager: bool, path: &[String]) -> AuthorityResult<()> {
    let mut app = ServerCli::command();
    app.build();
    let mut command = &mut app;
    for name in path {
        command = command
            .find_subcommand_mut(name)
            .ok_or("unknown server help command")?;
    }
    let styled = command.render_long_help();
    let raw = if ui.color() {
        styled.ansi().to_string()
    } else {
        styled.to_string()
    };
    page(ui, &presentation::markdown(&raw, ui.color()), no_pager)?;
    Ok(())
}
pub async fn serve(
    ui: &Ui,
    path: &std::path::Path,
    format: Format,
    local: bool,
) -> AuthorityResult<()> {
    crate::server_process::serve(ui, path, format, local, Default::default()).await
}

async fn run(ui: &Ui, cli: ServerCli) -> AuthorityResult<()> {
    let ServerCli {
        format,
        no_pager,
        command,
        ..
    } = cli;
    let Some(command) = command else {
        return help(ui, no_pager, &[]);
    };
    match command {
        ServerCommand::WorkflowHost(args) => crate::workflow_host::run(args).await,
        ServerCommand::ConversationMetadata(args) => {
            crate::conversation_metadata::run(ui, args).await
        }
        ServerCommand::Stack(args) => crate::stack_commands::run(ui, format, no_pager, args).await,
        ServerCommand::Init {
            local,
            hosted,
            state_dir,
            rustfs_executable,
            storage,
            public_url,
            bind,
            web_root,
        } => {
            if local == hosted {
                return Err("select exactly one of --local or --hosted".into());
            }
            if hosted {
                if storage != "native" {
                    return Err("hosted installations require embedded RustFS storage".into());
                }
                let token = credentials::operator_environment()?
                    .ok_or("JJ_STORE_OPERATOR_TOKEN is required for first hosted initialization")?;
                let initialized = jj_store_server::installation::initialize_hosted(
                    &state_dir,
                    &embedded_runtime(rustfs_executable)?,
                    public_url
                        .as_deref()
                        .ok_or("--public-url is required with --hosted")?,
                    bind,
                    web_root,
                    &token,
                )?;
                let text = format!(
                    "Hosted installation created at {}\nConfiguration: {}\nStorage: embedded RustFS\nTLS: external reverse proxy\n",
                    initialized.state_dir.display(),
                    initialized.config.display()
                );
                return emit(
                    ui,
                    format,
                    no_pager,
                    serde_json::to_value(initialized)?,
                    &text,
                );
            }
            let initialized = if storage == "filesystem" {
                if rustfs_executable.is_some() {
                    return Err("filesystem storage cannot configure RustFS".into());
                }
                jj_store_server::installation::initialize_filesystem(&state_dir)?
            } else {
                let runtime = embedded_runtime(rustfs_executable)?;
                jj_store_server::installation::initialize_local(&state_dir, &runtime)?
            };
            let text = format!(
                "Local installation created at {}\nConfiguration: {}\nBackups: disabled\n",
                initialized.state_dir.display(),
                initialized.config.display()
            );
            emit(
                ui,
                format,
                no_pager,
                serde_json::to_value(initialized)?,
                &text,
            )
        }
        ServerCommand::ServeHosted {
            state_dir,
            public_url,
            bind,
            rustfs_executable,
            web_root,
        } => {
            let config_path = ensure_hosted_installation(
                &state_dir,
                public_url,
                bind,
                rustfs_executable,
                web_root,
            )?;
            let mut config = Config::load(&config_path)?;
            apply_hosted_agent_environment(&mut config)?;
            apply_hosted_backup_environment(&mut config)?;
            crate::server_process::serve_config(
                ui,
                &config_path,
                config,
                format,
                false,
                Default::default(),
            )
            .await
        }
        ServerCommand::Healthcheck { config } => {
            let config = Config::load(&config)?;
            crate::server_healthcheck::check(&config).await
        }
        ServerCommand::Backup {
            command:
                BackupCommand::Create {
                    config,
                    target,
                    repo_id,
                },
        } => {
            let mut config = Config::load(&config)?;
            if config.backup.is_empty() {
                apply_hosted_backup_environment(&mut config)?;
            }
            let report = jj_store_server::backup::create(&config, &target, repo_id).await?;
            let text = format!(
                "Created verified restore point for repository {} on target {}\nEpoch: {}\nPosition: {}\nHeads: {}\nLatest advanced: {}\nObjects: {}\nBytes: {}\n",
                report.repository,
                report.target,
                report.epoch,
                report.position,
                report.heads.len(),
                report.latest_advanced,
                report.objects,
                report.bytes
            );
            emit(ui, format, no_pager, serde_json::to_value(report)?, &text)
        }
        ServerCommand::Backup {
            command:
                BackupCommand::Restore {
                    config,
                    target,
                    repo_id,
                },
        } => {
            let mut config = Config::load(&config)?;
            if config.backup.is_empty() {
                apply_hosted_backup_environment(&mut config)?;
            }
            let report = jj_store_server::backup::restore_latest(&config, &target, repo_id).await?;
            let text = format!(
                "Restored repository {} from target {}\nEpoch: {}\nPosition: {}\nHeads: {}\nObjects: {}\nBytes: {}\n",
                report.repository,
                report.target,
                report.epoch,
                report.position,
                report.heads.len(),
                report.objects,
                report.bytes
            );
            emit(ui, format, no_pager, serde_json::to_value(report)?, &text)
        }
        ServerCommand::Run {
            config,
            loopback_only,
            workflow_host,
            desktop,
        } => {
            crate::server_process::serve_with_workflows(
                ui,
                &config,
                format,
                loopback_only,
                desktop,
                workflow_host,
            )
            .await
        }
        ServerCommand::Identity(args) => {
            let (value, text) = crate::identity_commands::run(ui, args).await?;
            emit(ui, format, no_pager, value, &text)
        }
        ServerCommand::Token(args) => {
            let (value, text) = crate::token_commands::run(ui, args).await?;
            emit(ui, format, no_pager, value, &text)
        }
        ServerCommand::Repository {
            command:
                RepositoryCommand::Register {
                    config,
                    repo_id,
                    name,
                },
        } => {
            let config = Config::load(&config)?;
            let (installation, catalog) = match &config.access {
                jj_store_server::config::Access::LocalTrusted {
                    installation,
                    catalog,
                    ..
                }
                | jj_store_server::config::Access::Authenticated {
                    installation,
                    catalog,
                } => (installation, catalog),
            };
            let identity = jj_store_server::installation::Identity::load(installation)?;
            jj_store_server::installation::Catalog::load(catalog, &identity)?;
            let storage = jj_store_server::storage::AuthoritativeStorage::start(&config).await?;
            let snapshot =
                jj_store_wal::publication::ManifestSnapshot::load(storage.store(), repo_id).await?;
            if snapshot.manifest().repository != repo_id {
                storage.shutdown().await?;
                return Err("repository authority identity mismatch".into());
            }
            let name = name.unwrap_or_else(|| repo_id.to_string());
            let updated = jj_store_server::installation::Catalog::register(
                catalog,
                &identity,
                repo_id,
                name.clone(),
            )?;
            storage.shutdown().await?;
            emit(
                ui,
                format,
                no_pager,
                json!({"version":1,"repository":repo_id,"name":name,"catalog_entries":updated.repositories.len()}),
                &format!("Registered repository {name} ({repo_id})\n"),
            )
        }
        ServerCommand::Registry {
            command: RegistryCommand::Init { state_dir },
        } => {
            let initialized = jj_store_server::installation::initialize_registry(&state_dir)?;
            let text = format!(
                "Initialized authenticated repository registry at {}.\n",
                initialized.state_dir.display()
            );
            emit(
                ui,
                format,
                no_pager,
                serde_json::to_value(initialized)?,
                &text,
            )
        }
        ServerCommand::Config {
            command: ConfigCommand::Example,
        } => emit(
            ui,
            format,
            no_pager,
            json!({"version":1,"toml":jj_store_server::config::EXAMPLE}),
            jj_store_server::config::EXAMPLE,
        ),
        ServerCommand::Config {
            command: ConfigCommand::Check { config },
        } => {
            let config = Config::load(&config)?;
            emit(
                ui,
                format,
                no_pager,
                json!({"version":1,"valid":true,"configuration":config,"storage_readiness":"not checked"}),
                "Configuration is valid; storage readiness has not been checked.\n",
            )
        }
        ServerCommand::Doctor { config, repo_id } => {
            let config = Config::load(&config)?;
            match &config.access {
                jj_store_server::config::Access::LocalTrusted { rpc_socket, .. } => {
                    let heads = Connection::new_local(rpc_socket.clone(), repo_id)?
                        .connect()
                        .await?
                        .heads()
                        .await?;
                    let search = jj_store_server::search::diagnose_local(&config, repo_id).await;
                    let text = format!(
                        "Authoritative repository metadata is accessible. Search: {}.\n",
                        search.state.replace('_', " ")
                    );
                    emit(
                        ui,
                        format,
                        no_pager,
                        json!({"version":1,"repository":repo_id,"storage_ready":true,"heads":heads,"adapters":if search.configured {"search configured"} else {"not configured"},"search":search}),
                        &text,
                    )
                }
                jj_store_server::config::Access::Authenticated { .. } => {
                    let connection = Connection::new(
                        &config.public_url,
                        repo_id,
                        config.insecure_loopback,
                        None,
                    )?;
                    let report =
                        process::doctor(&config, repo_id, credentials::resolve(&connection)?)
                            .await?;
                    let text = format!(
                        "Authoritative repository metadata is accessible. Search: {}.\n",
                        report.search.state.replace('_', " ")
                    );
                    emit(ui, format, no_pager, serde_json::to_value(report)?, &text)
                }
            }
        }
        ServerCommand::Operator { command } => {
            let initialize = matches!(&command, OperatorCommand::Init { .. });
            match command {
                OperatorCommand::Init {
                    policy,
                    endpoint,
                    insecure_loopback,
                    principal,
                    permission,
                }
                | OperatorCommand::Grant {
                    policy,
                    endpoint,
                    insecure_loopback,
                    principal,
                    permission,
                } => {
                    let endpoint = canonical_endpoint(&endpoint, insecure_loopback)?;
                    let file = PolicyFile::new(policy)?;
                    let token = credentials::operator_provision(&endpoint)?;
                    if initialize {
                        file.initialize_permission(principal, &token, permission.into())?;
                    } else {
                        file.grant_permission(principal, &token, permission.into())?;
                    }
                    emit(
                        ui,
                        format,
                        no_pager,
                        json!({"version":1,"principal":principal,"token_id":token.id(),"endpoint":endpoint}),
                        &format!(
                            "Operator verifier stored. Principal: {principal}\nToken ID: {}\n",
                            token.id()
                        ),
                    )
                }
                OperatorCommand::List { policy } => {
                    let policy = PolicyFile::new(policy)?.read()?;
                    let tokens = policy.tokens();
                    let text = format!(
                        "Operator grants: {}\n{}",
                        tokens.len(),
                        tokens
                            .iter()
                            .map(|t| format!("  {} principal {}\n", t.id, t.principal))
                            .collect::<String>()
                    );
                    emit(
                        ui,
                        format,
                        no_pager,
                        json!({"version":1,"tokens":tokens}),
                        &text,
                    )
                }
                OperatorCommand::Revoke { policy, token_id } => {
                    let removed = PolicyFile::new(policy)?.revoke(token_id)?;
                    emit(
                        ui,
                        format,
                        no_pager,
                        json!({"version":1,"token_id":token_id,"removed":removed}),
                        &format!(
                            "Operator token {token_id}: {}\n",
                            if removed { "revoked" } else { "already absent" }
                        ),
                    )
                }
            }
        }
        ServerCommand::Version => emit(
            ui,
            format,
            no_pager,
            json!({"server":{"name":"jj-store","version":env!("CARGO_PKG_VERSION"),"upstream_jj":"0.45.1","source_revision":env!("JJ_STORE_REVISION"),"build_target":env!("JJ_STORE_TARGET"),"build_profile":env!("JJ_STORE_PROFILE")}}),
            &format!(
                "Server: jj-store {}\nUpstream JJ: 0.45.1\nSource revision: {}\nBuild target: {}\nBuild profile: {}\n",
                env!("CARGO_PKG_VERSION"),
                env!("JJ_STORE_REVISION"),
                env!("JJ_STORE_TARGET"),
                env!("JJ_STORE_PROFILE")
            ),
        ),
        ServerCommand::Completion { shell } => {
            clap_complete::generate(
                shell,
                &mut ServerCli::command(),
                "jj-store",
                &mut std::io::stdout(),
            );
            Ok(())
        }
        ServerCommand::Help { command, keyword } => {
            if let Some(keyword) = keyword {
                let doc = match keyword.as_str() {
                    "commands" => include_str!("../help/server-commands.md"),
                    "config" => include_str!("../help/server-config.md"),
                    "credentials" => include_str!("../help/server-operator.md"),
                    "pagination" => include_str!("../help/pagination.md"),
                    _ => unreachable!(),
                };
                page(ui, &presentation::markdown(doc, ui.color()), no_pager)?;
                Ok(())
            } else {
                help(ui, no_pager, &command)
            }
        }
    }
}

fn ensure_hosted_installation(
    state_dir: &std::path::Path,
    public_url: Option<String>,
    bind: SocketAddr,
    rustfs_executable: Option<PathBuf>,
    web_root: PathBuf,
) -> AuthorityResult<PathBuf> {
    let configured_public_url = match public_url {
        Some(value) => Some(value),
        None => match std::env::var("JJ_STORE_PUBLIC_URL") {
            Ok(value) => Some(value),
            Err(std::env::VarError::NotPresent) => None,
            Err(std::env::VarError::NotUnicode(_)) => {
                return Err("JJ_STORE_PUBLIC_URL must be valid UTF-8".into());
            }
        },
    };
    let config_path = state_dir.join(jj_store_server::installation::CONFIG_FILE);
    if config_path.is_file() {
        let config = Config::load(&config_path)?;
        if !config.reverse_proxy
            || config.tls.is_some()
            || !matches!(
                &config.access,
                jj_store_server::config::Access::Authenticated { .. }
            )
            || !matches!(
                &config.storage,
                jj_store_server::config::Storage::EmbeddedRustfs { .. }
            )
            || config.bind != bind
            || config.web_root.as_ref() != Some(&web_root)
            || configured_public_url
                .as_ref()
                .is_some_and(|expected| expected != &config.public_url)
        {
            return Err("existing state does not match the hosted container profile".into());
        }
        return Ok(config_path);
    }
    if state_dir.exists() {
        return Err("hosted state exists without a complete server configuration".into());
    }
    let public_url = configured_public_url
        .filter(|value| !value.is_empty())
        .ok_or("JJ_STORE_PUBLIC_URL or --public-url is required for first hosted initialization")?;
    let operator = credentials::operator_environment()?
        .ok_or("JJ_STORE_OPERATOR_TOKEN is required for first hosted initialization")?;
    jj_store_server::installation::initialize_hosted(
        state_dir,
        &embedded_runtime(rustfs_executable)?,
        &public_url,
        bind,
        Some(web_root),
        &operator,
    )?;
    Ok(config_path)
}

fn apply_hosted_agent_environment(config: &mut Config) -> AuthorityResult<()> {
    if config.remote_agents.is_some() {
        return Ok(());
    }
    let acp = std::env::var_os("JJ_STORE_ACP_EXECUTABLE").filter(|value| !value.is_empty());
    let jj = std::env::var_os("JJ_STORE_AGENT_JJ_EXECUTABLE").filter(|value| !value.is_empty());
    let (acp, jj) = match (acp, jj) {
        (Some(acp), Some(jj)) => (acp, jj),
        (None, None) => return Ok(()),
        _ => return Err("hosted agent runtime requires both ACP and JJ executables".into()),
    };
    let acp = PathBuf::from(acp);
    let jj = PathBuf::from(jj);
    if !acp.is_absolute() || !jj.is_absolute() || !acp.is_file() || !jj.is_file() {
        return Err("hosted agent runtime executables must be absolute regular files".into());
    }
    config.remote_agents = Some(jj_store_server::remote_agents::Configuration {
        acp_executable: acp,
        jj_executable: jj,
        agents: Vec::new(),
    });
    config.validate()?;
    Ok(())
}

fn apply_hosted_backup_environment(config: &mut Config) -> AuthorityResult<()> {
    use jj_store_server::config::{Backup, CredentialReference};
    let endpoint = std::env::var("JJ_STORE_BACKUP_ENDPOINT").ok();
    let bucket = std::env::var("JJ_STORE_BACKUP_BUCKET").ok();
    let access =
        std::env::var_os("JJ_STORE_BACKUP_ACCESS_KEY").is_some_and(|value| !value.is_empty());
    let secret =
        std::env::var_os("JJ_STORE_BACKUP_SECRET_KEY").is_some_and(|value| !value.is_empty());
    let configured = [endpoint.is_some(), bucket.is_some(), access, secret];
    if configured.iter().all(|configured| !configured) {
        return Ok(());
    }
    if configured.iter().any(|configured| !configured) {
        return Err("hosted backup requires endpoint, bucket, access key and secret key".into());
    }
    if !config.backup.is_empty() {
        return Err("hosted backup environment cannot replace configured backup targets".into());
    }
    let interval_seconds = match std::env::var("JJ_STORE_BACKUP_INTERVAL_SECONDS") {
        Ok(value) => value
            .parse::<u64>()
            .ok()
            .filter(|seconds| (1..=7 * 24 * 60 * 60).contains(seconds))
            .ok_or("JJ_STORE_BACKUP_INTERVAL_SECONDS is outside the supported range")?,
        Err(std::env::VarError::NotPresent) => 3600,
        Err(std::env::VarError::NotUnicode(_)) => {
            return Err("JJ_STORE_BACKUP_INTERVAL_SECONDS must be valid UTF-8".into());
        }
    };
    config.backup.push(Backup::WalCopy {
        name: "r2".into(),
        endpoint: endpoint.unwrap(),
        bucket: bucket.unwrap(),
        region: std::env::var("JJ_STORE_BACKUP_REGION").unwrap_or_else(|_| "auto".into()),
        interval_seconds,
        insecure_loopback: false,
        credentials: CredentialReference::Environment {
            access_key: "JJ_STORE_BACKUP_ACCESS_KEY".into(),
            secret_key: "JJ_STORE_BACKUP_SECRET_KEY".into(),
            session_token: std::env::var_os("JJ_STORE_BACKUP_SESSION_TOKEN")
                .is_some_and(|value| !value.is_empty())
                .then(|| "JJ_STORE_BACKUP_SESSION_TOKEN".into()),
        },
    });
    config.validate()?;
    Ok(())
}

fn embedded_runtime(explicit: Option<PathBuf>) -> AuthorityResult<PathBuf> {
    let executable = std::env::current_exe()?;
    let mut candidates = Vec::new();
    if let Some(path) = explicit {
        candidates.push(path);
    }
    if let Some(path) = std::env::var_os("JJ_STORE_RUSTFS_RUNTIME") {
        candidates.push(path.into());
    }
    if let Some(parent) = executable.parent() {
        candidates.push(parent.join("jj-store-rustfs"));
        if let Some(root) = parent.parent().and_then(std::path::Path::parent) {
            candidates.push(root.join("runtime/embedded-rustfs/target/debug/jj-store-rustfs"));
        }
    }
    candidates
        .into_iter()
        .find_map(|path| path.canonicalize().ok().filter(|path| path.is_file()))
        .ok_or_else(|| {
            "embedded RustFS runtime not found; install the paired executable or pass --rustfs-executable"
                .into()
        })
}

fn page(ui: &Ui, text: &str, no_pager: bool) -> AuthorityResult<()> {
    presentation::page(ui, text, no_pager).map_err(|_| "terminal output failed".into())
}

/// Upstream CliRunner installs a process-exiting signal handler. On Unix,
/// replacing the process resets that handler and lets the foreground server own
/// graceful shutdown. The sibling binary is resolved from this build, not PATH.
pub fn serve_local(ui: &Ui, path: &std::path::Path, format: Format) -> AuthorityResult<()> {
    let config = Config::load(path)?;
    if !config.bind.ip().is_loopback() {
        return Err("serve-local requires a literal loopback listener".into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt as _;
        let executable = std::env::current_exe()?
            .parent()
            .ok_or("missing executable directory")?
            .join("jj-store");
        let error = std::process::Command::new(executable)
            .args([
                "--no-pager",
                "--color",
                if ui.color() { "always" } else { "never" },
                "--format",
                if format == Format::Json {
                    "json"
                } else {
                    "text"
                },
                "run",
                "--loopback-only",
                "--config",
            ])
            .arg(path)
            .exec();
        Err(format!(
            "could not start paired jj-store binary: {error}; build both development executables"
        )
        .into())
    }
    #[cfg(not(unix))]
    {
        let _ = (ui, format);
        Err("serve-local process handoff is not qualified on this platform; run the paired jj-store run --loopback-only command".into())
    }
}
