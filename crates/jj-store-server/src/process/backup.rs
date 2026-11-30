//! Process-owned asynchronous verified native backup workers.
use super::*;
use crate::config::Backup;
use jj_store_adapters::backup::{BackupIdentity, BackupOutcome, Target};
use jj_store_http::VerifiedRestorePoint as HttpRestorePoint;
use jj_store_object::s3::{self, S3Store};
use jj_store_service::{auth::Permission, registry::RepositoryRegistry as _};
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) struct Prepared {
    targets: Vec<PreparedTarget>,
    host: jj_store_service::administration::RepositoryHost,
    registry: Arc<Registry>,
    principal: jj_store_model::PrincipalId,
    statuses: BackupStatuses,
    max_blob_bytes: u64,
}

#[derive(Clone)]
struct PreparedTarget {
    name: String,
    interval: Duration,
    target: Target,
}

pub(super) struct Running {
    stop: tokio::sync::watch::Sender<bool>,
    tasks: Vec<tokio::task::JoinHandle<()>>,
}

pub(super) fn prepare(
    config: &Config,
    host: Option<jj_store_service::administration::RepositoryHost>,
    registry: Arc<Registry>,
    principal: jj_store_model::PrincipalId,
) -> Result<(Option<Prepared>, BackupStatuses)> {
    let statuses = BackupStatuses::new(
        config
            .backup
            .iter()
            .map(|target| BackupStatus {
                target: target.name().to_owned(),
                driver: "wal-copy".into(),
                transfer: BackupTransfer {
                    state: "idle".into(),
                    completed_objects: 0,
                    total_objects: None,
                    completed_bytes: 0,
                    total_bytes: None,
                },
                last_verified_restore_point: None,
            })
            .collect(),
    );
    if config.backup.is_empty() {
        return Ok((None, statuses));
    }
    let host = host.ok_or(Error::Config("backup requires native authority"))?;
    let mut targets = Vec::with_capacity(config.backup.len());
    for configured in &config.backup {
        let Backup::WalCopy {
            name,
            endpoint,
            bucket,
            region,
            interval_seconds,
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
                max_object_bytes: (config.limits.max_blob_bytes
                    + jj_store_model::envelope::HEADER_LEN as u64)
                    .max(16 * 1024 * 1024),
                timeout: Duration::from_secs(config.limits.request_seconds),
            })
            .map_err(|_| Error::Config("backup storage client"))?,
        );
        targets.push(PreparedTarget {
            name: name.clone(),
            interval: Duration::from_secs(*interval_seconds),
            target: Target::new(
                store,
                BackupIdentity::new(name, endpoint, bucket, region)
                    .map_err(|_| Error::Config("backup identity"))?,
            ),
        });
    }
    Ok((
        Some(Prepared {
            targets,
            host,
            registry,
            principal,
            statuses: statuses.clone(),
            max_blob_bytes: config.limits.max_blob_bytes,
        }),
        statuses,
    ))
}

impl Prepared {
    pub(super) fn start(self) -> Running {
        let (stop, _) = tokio::sync::watch::channel(false);
        let mut tasks = Vec::with_capacity(self.targets.len());
        for target in self.targets {
            let context = WorkerContext {
                host: self.host.clone(),
                registry: self.registry.clone(),
                principal: self.principal,
                statuses: self.statuses.clone(),
                max_blob_bytes: self.max_blob_bytes,
            };
            let receiver = stop.subscribe();
            tasks.push(tokio::spawn(run_target(context, target, receiver)));
        }
        Running { stop, tasks }
    }
}

impl Running {
    pub(super) async fn shutdown(mut self) -> Result<()> {
        let _ = self.stop.send(true);
        let mut clean = true;
        for mut task in self.tasks.drain(..) {
            if tokio::time::timeout(Duration::from_secs(5), &mut task)
                .await
                .is_err()
            {
                task.abort();
                let _ = task.await;
                clean = false;
            }
        }
        if clean {
            Ok(())
        } else {
            Err(Error::Service(
                "backup worker shutdown exceeded five seconds",
            ))
        }
    }
}

#[derive(Clone)]
struct WorkerContext {
    host: jj_store_service::administration::RepositoryHost,
    registry: Arc<Registry>,
    principal: jj_store_model::PrincipalId,
    statuses: BackupStatuses,
    max_blob_bytes: u64,
}

async fn run_target(
    context: WorkerContext,
    target: PreparedTarget,
    mut stop: tokio::sync::watch::Receiver<bool>,
) {
    loop {
        if *stop.borrow() {
            return;
        }
        let repositories = match context.registry.snapshot(None).await {
            Ok(snapshot) => snapshot.repositories,
            Err(_) => {
                degraded(&context.statuses, &target.name);
                Vec::new()
            }
        };
        for repository in repositories {
            if *stop.borrow() {
                return;
            }
            let mut completed = false;
            for attempt in 0..3u32 {
                transferring(&context.statuses, &target.name);
                let backup = backup_one(&context, &target, repository.id);
                let result = tokio::select! {
                    _ = stop.changed() => return,
                    result = backup => result,
                };
                match result {
                    Ok(outcome) => {
                        verified(&context.statuses, &target.name, outcome);
                        completed = true;
                        break;
                    }
                    Err(_) if attempt < 2 => {
                        degraded(&context.statuses, &target.name);
                        let backoff = Duration::from_secs(1u64 << attempt);
                        tokio::select! {
                            _ = stop.changed() => return,
                            _ = tokio::time::sleep(backoff) => {}
                        }
                    }
                    Err(_) => degraded(&context.statuses, &target.name),
                }
            }
            if !completed {
                eprintln!(
                    "Backup target {} could not verify repository {} after bounded retries",
                    target.name, repository.id
                );
            }
        }
        tokio::select! {
            _ = stop.changed() => return,
            _ = tokio::time::sleep(target.interval) => {}
        }
    }
}

async fn backup_one(
    context: &WorkerContext,
    prepared: &PreparedTarget,
    repository: RepositoryId,
) -> Result<BackupOutcome> {
    let session = context
        .host
        .endpoint(repository)
        .and_then(|endpoint| endpoint.bind_local_trusted(context.principal, Permission::Read))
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
    let transfer = prepared
        .target
        .begin(repository, &point, verified_at_millis)
        .map_err(|_| Error::Service("backup transfer preparation"))?;
    let copied = session
        .copy_backup_to(transfer.store(), context.max_blob_bytes)
        .await
        .map_err(|_| Error::Service("backup native copy"))?;
    prepared
        .target
        .finalize(transfer, &copied)
        .await
        .map_err(|_| Error::Service("backup verification"))
}

fn transferring(statuses: &BackupStatuses, target: &str) {
    statuses.update(target, |status| {
        status.transfer.state = "transferring".into();
        status.transfer.completed_objects = 0;
        status.transfer.total_objects = None;
        status.transfer.completed_bytes = 0;
        status.transfer.total_bytes = None;
    });
}

fn degraded(statuses: &BackupStatuses, target: &str) {
    statuses.update(target, |status| status.transfer.state = "degraded".into());
}

fn verified(statuses: &BackupStatuses, target: &str, outcome: BackupOutcome) {
    statuses.update(target, |status| {
        status.transfer.state = "verified".into();
        status.transfer.completed_objects = outcome.objects;
        status.transfer.total_objects = Some(outcome.objects);
        status.transfer.completed_bytes = outcome.bytes;
        status.transfer.total_bytes = Some(outcome.bytes);
        let point = outcome.restore_point;
        let operation = *point
            .heads
            .iter()
            .next()
            .expect("verified backup has at least one head");
        status.last_verified_restore_point = Some(HttpRestorePoint {
            repository: point.repository,
            epoch: point.epoch,
            position: point.position,
            operation,
            heads: point.heads,
            verified_at_millis: point.verified_at_millis,
        });
    });
}
