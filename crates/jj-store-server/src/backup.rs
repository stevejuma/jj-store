//! Deliberate offline restore orchestration for configured verified backups.
use crate::{
    Error, Result,
    config::{Access, Backup, Config, Storage},
    installation::Identity,
    storage::AuthoritativeStorage,
};
use jj_store_adapters::backup::{BackupIdentity, BackupOutcome, RestoreOutcome, Target};
use jj_store_model as m;
use jj_store_object::s3::{self, S3Store};
use jj_store_service::auth::Permission;
use serde::Serialize;
use std::{
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Debug, Serialize)]
pub struct CreateReport {
    pub version: u32,
    pub target: String,
    pub repository: m::RepositoryId,
    pub epoch: m::EpochId,
    pub position: u64,
    pub heads: std::collections::BTreeSet<m::OperationId>,
    pub manifest_digest: String,
    pub certificate_key: String,
    pub latest_advanced: bool,
    pub objects: u64,
    pub bytes: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct RestoreReport {
    pub version: u32,
    pub target: String,
    pub repository: m::RepositoryId,
    pub epoch: m::EpochId,
    pub position: u64,
    pub heads: std::collections::BTreeSet<m::OperationId>,
    pub manifest_digest: String,
    pub certificate_key: String,
    pub objects: u64,
    pub bytes: u64,
}

/// Capture one repository into a configured verified target while serving is offline.
pub async fn create(
    config: &Config,
    target_name: &str,
    repository: m::RepositoryId,
) -> Result<CreateReport> {
    config.validate()?;
    if matches!(config.storage, Storage::Filesystem) {
        return Err(Error::Config(
            "offline backup create requires native authority storage",
        ));
    }
    let _state_lock = if matches!(config.storage, Storage::ExternalS3 { .. }) {
        std::fs::create_dir_all(&config.state_dir)?;
        Some(crate::policy::exclusive_lock(
            &config.state_dir.join("server.lock"),
        )?)
    } else {
        None
    };
    let target = configured_target(config, target_name)?;
    let storage = AuthoritativeStorage::start(config).await?;
    let result = async {
        let installation = match &config.access {
            Access::Authenticated { installation, .. }
            | Access::LocalTrusted { installation, .. } => installation,
        };
        let identity = Identity::load(installation)?;
        let session = config
            .host(storage.store())?
            .endpoint(repository)
            .and_then(|endpoint| {
                endpoint
                    .bind_local_trusted(identity.principal(b"verified-backup"), Permission::Read)
            })
            .map_err(|_| Error::Service("backup source binding"))?
            .into_session();
        let verified_at_millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| Error::Service("backup clock"))?
            .as_millis()
            .try_into()
            .map_err(|_| Error::Service("backup clock"))?;
        let mut random = [0u8; 16];
        getrandom::fill(&mut random).map_err(|_| Error::Service("backup point identity"))?;
        let point = format!("{verified_at_millis}-{}", hex::encode(random));
        let transfer = target
            .begin(repository, &point, verified_at_millis)
            .map_err(|_| Error::Service("backup transfer preparation"))?;
        let copied = session
            .copy_backup_to(transfer.store(), config.limits.max_blob_bytes)
            .await
            .map_err(|_| Error::Service("backup native copy"))?;
        let outcome = target
            .finalize(transfer, &copied)
            .await
            .map_err(|_| Error::Service("backup verification"))?;
        Ok(create_report(target_name, outcome))
    }
    .await;
    let stopped = storage.shutdown().await;
    match (result, stopped) {
        (Ok(report), Ok(())) => Ok(report),
        (Err(error), _) => Err(error),
        (Ok(_), Err(error)) => Err(error),
    }
}

/// Restore the selected repository while the destination service is offline.
pub async fn restore_latest(
    config: &Config,
    target_name: &str,
    repository: m::RepositoryId,
) -> Result<RestoreReport> {
    config.validate()?;
    if !matches!(config.storage, Storage::EmbeddedRustfs { .. }) {
        return Err(Error::Config(
            "offline backup restore requires embedded RustFS destination storage",
        ));
    }
    let target = configured_target(config, target_name)?;
    let storage = AuthoritativeStorage::start(config).await?;
    let result = async {
        let destination = storage.store();
        let max_object_bytes =
            (config.limits.max_blob_bytes + m::envelope::HEADER_LEN as u64).max(16 * 1024 * 1024);
        let restored = target
            .restore_latest(destination.clone(), repository, max_object_bytes)
            .await
            .map_err(|_| Error::Service("backup restore verification"))?;
        verify_restored(config, destination, &restored).await?;
        Ok(report(target_name, restored))
    }
    .await;
    let stopped = storage.shutdown().await;
    match (result, stopped) {
        (Ok(report), Ok(())) => Ok(report),
        (Err(error), _) => Err(error),
        (Ok(_), Err(error)) => Err(error),
    }
}

fn configured_target(config: &Config, target_name: &str) -> Result<Target> {
    let configured = config
        .backup
        .iter()
        .find(|target| target.name() == target_name)
        .ok_or(Error::Config("backup target is not configured"))?;
    let Backup::WalCopy {
        name,
        endpoint,
        bucket,
        region,
        interval_seconds: _,
        insecure_loopback,
        credentials,
    } = configured;
    let store = Arc::new(
        S3Store::new(s3::Config {
            endpoint: endpoint.clone(),
            bucket: bucket.clone(),
            region: region.clone(),
            credentials: crate::storage::resolve_credentials(credentials)?,
            allow_http_loopback: *insecure_loopback,
            max_object_bytes: (config.limits.max_blob_bytes + m::envelope::HEADER_LEN as u64)
                .max(16 * 1024 * 1024),
            timeout: Duration::from_secs(config.limits.request_seconds),
        })
        .map_err(|_| Error::Config("backup storage client"))?,
    );
    Ok(Target::new(
        store,
        BackupIdentity::new(name, endpoint, bucket, region)
            .map_err(|_| Error::Config("backup identity"))?,
    ))
}

async fn verify_restored(
    config: &Config,
    store: Arc<S3Store>,
    restored: &RestoreOutcome,
) -> Result<()> {
    let installation = match &config.access {
        Access::Authenticated { installation, .. } | Access::LocalTrusted { installation, .. } => {
            installation
        }
    };
    let identity = Identity::load(installation)?;
    let session = config
        .host(store)?
        .endpoint(restored.restore_point.repository)
        .and_then(|endpoint| {
            endpoint.bind_local_trusted(identity.principal(b"verified-restore"), Permission::Read)
        })
        .map_err(|_| Error::Service("restored repository binding"))?
        .into_session();
    session
        .verify_backup_restore(&restored.restore_point)
        .await
        .map_err(|_| Error::Service("restored repository closure"))?;
    Ok(())
}

fn report(target: &str, restored: RestoreOutcome) -> RestoreReport {
    let point = restored.restore_point;
    RestoreReport {
        version: 1,
        target: target.to_owned(),
        repository: point.repository,
        epoch: point.epoch,
        position: point.position,
        heads: point.heads,
        manifest_digest: point.manifest_digest,
        certificate_key: point.certificate_key,
        objects: restored.objects,
        bytes: restored.bytes,
    }
}

fn create_report(target: &str, outcome: BackupOutcome) -> CreateReport {
    let point = outcome.restore_point;
    CreateReport {
        version: 1,
        target: target.to_owned(),
        repository: point.repository,
        epoch: point.epoch,
        position: point.position,
        heads: point.heads,
        manifest_digest: point.manifest_digest,
        certificate_key: point.certificate_key,
        latest_advanced: outcome.latest_advanced,
        objects: outcome.objects,
        bytes: outcome.bytes,
    }
}
