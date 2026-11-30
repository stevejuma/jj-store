//! Immutable, inventory-driven native repository backup and offline restore.
//! The source repository remains authoritative; this module never publishes it.
use crate::{Error, Result};
use async_trait::async_trait;
use jj_store_model as m;
use jj_store_object::{
    ByteRange, Condition, Download, Key, Metadata, ObjectStore, StagedUpload, VersionToken,
    WriteOutcome,
};
use jj_store_wal::publication::{ManifestSnapshot, NativeCopyOutcome};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use sha2::{Digest as _, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, Mutex},
};

const FORMAT: u32 = 1;
const MAX_DESCRIPTOR_BYTES: u64 = 16 * 1024 * 1024;
const MAX_CONTROL_BYTES: u64 = 128 * 1024;
const MAX_OBJECTS: usize = 1_000_000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackupIdentity {
    pub name: String,
    pub destination: String,
}

impl BackupIdentity {
    pub fn new(name: &str, endpoint: &str, bucket: &str, region: &str) -> Result<Self> {
        let bounded = |value: &str, max: usize| {
            !value.is_empty() && value.len() <= max && !value.chars().any(char::is_control)
        };
        if !bounded(name, 64)
            || name.contains('/')
            || !bounded(endpoint, 2048)
            || !bounded(bucket, 63)
            || !bounded(region, 128)
        {
            return Err(Error::Invalid);
        }
        Ok(Self {
            name: name.to_owned(),
            destination: digest(
                format!("jj-store-backup-destination-v1\n{name}\n{endpoint}\n{bucket}\n{region}")
                    .as_bytes(),
            ),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackupObject {
    pub key: String,
    pub bytes: u64,
    pub sha256: String,
    pub destination_version: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Inventory {
    pub version: u32,
    pub target: BackupIdentity,
    pub repository: m::RepositoryId,
    pub epoch: m::EpochId,
    pub position: u64,
    pub heads: BTreeSet<m::OperationId>,
    pub manifest_digest: String,
    pub objects: Vec<BackupObject>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Certificate {
    pub version: u32,
    pub target: BackupIdentity,
    pub repository: m::RepositoryId,
    pub epoch: m::EpochId,
    pub position: u64,
    pub heads: BTreeSet<m::OperationId>,
    pub manifest_digest: String,
    pub inventory_key: String,
    pub inventory_sha256: String,
    pub verified_at_millis: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LatestVerified {
    version: u32,
    target: BackupIdentity,
    repository: m::RepositoryId,
    epoch: m::EpochId,
    position: u64,
    heads: BTreeSet<m::OperationId>,
    manifest_digest: String,
    certificate_key: String,
    certificate_sha256: String,
    verified_at_millis: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedRestorePoint {
    pub repository: m::RepositoryId,
    pub epoch: m::EpochId,
    pub position: u64,
    pub heads: BTreeSet<m::OperationId>,
    pub manifest_digest: String,
    pub certificate_key: String,
    pub verified_at_millis: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupOutcome {
    pub restore_point: VerifiedRestorePoint,
    pub latest_advanced: bool,
    pub objects: u64,
    pub bytes: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RestoreOutcome {
    pub restore_point: VerifiedRestorePoint,
    pub objects: u64,
    pub bytes: u64,
}

#[derive(Clone)]
pub struct Target {
    store: Arc<dyn ObjectStore>,
    identity: BackupIdentity,
}

impl Target {
    pub fn new(store: Arc<dyn ObjectStore>, identity: BackupIdentity) -> Self {
        Self { store, identity }
    }

    pub fn identity(&self) -> &BackupIdentity {
        &self.identity
    }

    pub fn begin(
        &self,
        repository: m::RepositoryId,
        point: &str,
        verified_at_millis: i64,
    ) -> Result<Transfer> {
        if verified_at_millis <= 0
            || point.is_empty()
            || point.len() > 128
            || point
                .bytes()
                .any(|byte| !byte.is_ascii_hexdigit() && byte != b'-')
        {
            return Err(Error::Invalid);
        }
        let prefix = format!(
            "{}/points/{point}/objects",
            self.repository_prefix(repository)
        );
        let recording = Arc::new(RecordingStore {
            inner: self.store.clone(),
            prefix,
            objects: Default::default(),
        });
        Ok(Transfer {
            store: recording,
            repository,
            verified_at_millis,
            point: point.to_owned(),
        })
    }

    pub async fn finalize(
        &self,
        transfer: Transfer,
        copied: &NativeCopyOutcome,
    ) -> Result<BackupOutcome> {
        let manifest = copied.snapshot.manifest();
        if manifest.repository != transfer.repository {
            return Err(Error::Corrupt);
        }
        let manifest_digest = copied.snapshot.digest().to_string();
        let expected = copied
            .native_objects
            .checked_add(copied.control_records)
            .and_then(|count| count.checked_add(1))
            .ok_or(Error::Limit)?;
        let objects = transfer.store.snapshot()?;
        if objects.len() != expected || objects.len() > MAX_OBJECTS {
            return Err(Error::Corrupt);
        }
        let manifest_key = format!("repos/{}/manifest.json", transfer.repository);
        if !objects.iter().any(|object| object.key == manifest_key) {
            return Err(Error::Corrupt);
        }
        let inventory = Inventory {
            version: FORMAT,
            target: self.identity.clone(),
            repository: transfer.repository,
            epoch: manifest.epoch,
            position: manifest.published.0,
            heads: manifest.heads.clone(),
            manifest_digest: manifest_digest.clone(),
            objects,
        };
        validate_inventory(&inventory)?;
        let point_prefix = format!(
            "{}/points/{}",
            self.repository_prefix(transfer.repository),
            transfer.point
        );
        let inventory_key = format!("{point_prefix}/inventory.json");
        let inventory_bytes = encode(&inventory, MAX_DESCRIPTOR_BYTES)?;
        put_immutable(
            &self.store,
            &Key::new(inventory_key.clone())?,
            &inventory_bytes,
            MAX_DESCRIPTOR_BYTES,
        )
        .await?;
        let certificate = Certificate {
            version: FORMAT,
            target: self.identity.clone(),
            repository: transfer.repository,
            epoch: manifest.epoch,
            position: manifest.published.0,
            heads: manifest.heads.clone(),
            manifest_digest,
            inventory_key,
            inventory_sha256: digest(&inventory_bytes),
            verified_at_millis: transfer.verified_at_millis,
        };
        let certificate_key = format!("{point_prefix}/certificate.json");
        let certificate_bytes = encode(&certificate, MAX_CONTROL_BYTES)?;
        put_immutable(
            &self.store,
            &Key::new(certificate_key.clone())?,
            &certificate_bytes,
            MAX_CONTROL_BYTES,
        )
        .await?;
        let candidate = LatestVerified {
            version: FORMAT,
            target: self.identity.clone(),
            repository: certificate.repository,
            epoch: certificate.epoch,
            position: certificate.position,
            heads: certificate.heads.clone(),
            manifest_digest: certificate.manifest_digest.clone(),
            certificate_key,
            certificate_sha256: digest(&certificate_bytes),
            verified_at_millis: certificate.verified_at_millis,
        };
        let (selected, latest_advanced) = self.advance_latest(candidate).await?;
        Ok(BackupOutcome {
            restore_point: selected.into(),
            latest_advanced,
            objects: inventory.objects.len() as u64,
            bytes: inventory.objects.iter().map(|object| object.bytes).sum(),
        })
    }

    pub async fn latest(
        &self,
        repository: m::RepositoryId,
    ) -> Result<Option<VerifiedRestorePoint>> {
        match self.read_latest(repository).await? {
            Some((latest, _)) => Ok(Some(latest.into())),
            None => Ok(None),
        }
    }

    pub async fn restore_latest(
        &self,
        destination: Arc<dyn ObjectStore>,
        repository: m::RepositoryId,
        max_object_bytes: u64,
    ) -> Result<RestoreOutcome> {
        if max_object_bytes == 0 {
            return Err(Error::Invalid);
        }
        let (latest, _) = self
            .read_latest(repository)
            .await?
            .ok_or(Error::Unavailable)?;
        validate_latest(&latest, &self.identity, repository)?;
        let certificate_bytes = read_bytes(
            &self.store,
            &Key::new(latest.certificate_key.clone())?,
            MAX_CONTROL_BYTES,
        )
        .await?
        .0;
        if digest(&certificate_bytes) != latest.certificate_sha256 {
            return Err(Error::Corrupt);
        }
        let certificate: Certificate = decode(&certificate_bytes)?;
        validate_certificate(&certificate, &latest)?;
        let inventory_bytes = read_bytes(
            &self.store,
            &Key::new(certificate.inventory_key.clone())?,
            MAX_DESCRIPTOR_BYTES,
        )
        .await?
        .0;
        if digest(&inventory_bytes) != certificate.inventory_sha256 {
            return Err(Error::Corrupt);
        }
        let inventory: Inventory = decode(&inventory_bytes)?;
        validate_inventory_for(&inventory, &certificate)?;
        let manifest_key = format!("repos/{repository}/manifest.json");
        let manifest_index = inventory
            .objects
            .binary_search_by(|object| object.key.as_str().cmp(&manifest_key))
            .map_err(|_| Error::Corrupt)?;
        let mut order = (0..inventory.objects.len())
            .filter(|index| *index != manifest_index)
            .collect::<Vec<_>>();
        order.push(manifest_index);
        let point_prefix = certificate
            .inventory_key
            .strip_suffix("/inventory.json")
            .ok_or(Error::Corrupt)?;
        let mut bytes = 0u64;
        for index in order {
            let object = &inventory.objects[index];
            if object.bytes > max_object_bytes {
                return Err(Error::Limit);
            }
            let source_key = Key::new(format!("{point_prefix}/objects/{}", object.key))?;
            let (body, version) = read_bytes(&self.store, &source_key, max_object_bytes).await?;
            if body.len() as u64 != object.bytes
                || digest(&body) != object.sha256
                || version.as_str() != object.destination_version
            {
                return Err(Error::Corrupt);
            }
            put_immutable(
                &destination,
                &Key::new(object.key.clone())?,
                &body,
                max_object_bytes,
            )
            .await?;
            bytes = bytes.checked_add(object.bytes).ok_or(Error::Limit)?;
        }
        let restored = ManifestSnapshot::load(destination, repository)
            .await
            .map_err(Error::from)?;
        if restored.digest().to_string() != inventory.manifest_digest
            || restored.manifest().epoch != inventory.epoch
            || restored.manifest().published.0 != inventory.position
            || restored.manifest().heads != inventory.heads
        {
            return Err(Error::Corrupt);
        }
        Ok(RestoreOutcome {
            restore_point: latest.into(),
            objects: inventory.objects.len() as u64,
            bytes,
        })
    }

    fn repository_prefix(&self, repository: m::RepositoryId) -> String {
        format!(
            "jj-store-backup/v1/targets/{}/repos/{repository}",
            self.identity.destination
        )
    }

    fn latest_key(&self, repository: m::RepositoryId) -> Result<Key> {
        Ok(Key::new(format!(
            "{}/latest-verified.json",
            self.repository_prefix(repository)
        ))?)
    }

    async fn read_latest(
        &self,
        repository: m::RepositoryId,
    ) -> Result<Option<(LatestVerified, VersionToken)>> {
        let key = self.latest_key(repository)?;
        match read_bytes(&self.store, &key, MAX_CONTROL_BYTES).await {
            Ok((bytes, version)) => Ok(Some((decode(&bytes)?, version))),
            Err(Error::Unavailable) => match self.store.head(&key).await {
                Err(jj_store_object::Error::NotFound) => Ok(None),
                _ => Err(Error::Unavailable),
            },
            Err(error) => Err(error),
        }
    }

    async fn advance_latest(&self, candidate: LatestVerified) -> Result<(LatestVerified, bool)> {
        validate_latest(&candidate, &self.identity, candidate.repository)?;
        let key = self.latest_key(candidate.repository)?;
        let bytes = encode(&candidate, MAX_CONTROL_BYTES)?;
        for _ in 0..8 {
            let current = self.read_latest(candidate.repository).await?;
            if let Some((current, _)) = &current {
                validate_latest(current, &self.identity, candidate.repository)?;
                if current.epoch != candidate.epoch {
                    return Err(Error::CursorConflict);
                }
                if current.manifest_digest == candidate.manifest_digest {
                    return Ok((current.clone(), false));
                }
                if current.position > candidate.position
                    || (current.position == candidate.position
                        && current.verified_at_millis >= candidate.verified_at_millis)
                {
                    return Ok((current.clone(), false));
                }
            }
            let condition = current.as_ref().map_or(Condition::Absent, |(_, version)| {
                Condition::Matches(version.clone())
            });
            let upload = StagedUpload::from_bytes(&bytes, MAX_CONTROL_BYTES).await?;
            match self.store.put(&key, condition, &upload).await? {
                WriteOutcome::Applied(_) => return Ok((candidate, true)),
                WriteOutcome::PreconditionFailed => continue,
                WriteOutcome::Unknown => {
                    if let Ok((observed, _)) =
                        read_bytes(&self.store, &key, MAX_CONTROL_BYTES).await
                        && observed == bytes
                    {
                        return Ok((candidate, true));
                    }
                }
            }
        }
        Err(Error::CursorConflict)
    }
}

impl From<LatestVerified> for VerifiedRestorePoint {
    fn from(value: LatestVerified) -> Self {
        Self {
            repository: value.repository,
            epoch: value.epoch,
            position: value.position,
            heads: value.heads,
            manifest_digest: value.manifest_digest,
            certificate_key: value.certificate_key,
            verified_at_millis: value.verified_at_millis,
        }
    }
}

pub struct Transfer {
    store: Arc<RecordingStore>,
    repository: m::RepositoryId,
    verified_at_millis: i64,
    point: String,
}

impl Transfer {
    pub fn store(&self) -> Arc<dyn ObjectStore> {
        self.store.clone()
    }
}

struct RecordingStore {
    inner: Arc<dyn ObjectStore>,
    prefix: String,
    objects: Mutex<BTreeMap<String, BackupObject>>,
}

impl RecordingStore {
    fn mapped(&self, key: &Key) -> jj_store_object::Result<Key> {
        Key::new(format!("{}/{}", self.prefix, key.as_str()))
    }

    fn snapshot(&self) -> Result<Vec<BackupObject>> {
        let objects = self.objects.lock().map_err(|_| Error::Unavailable)?;
        Ok(objects.values().cloned().collect())
    }

    async fn record(&self, source: &Key, mapped: &Key, upload: &StagedUpload) -> Result<()> {
        let download = self.inner.get(mapped, None).await?;
        let version = download.metadata.version.clone();
        let bytes = download.read_bounded(upload.len()).await?;
        if bytes.len() as u64 != upload.len() || digest(&bytes) != hex::encode(upload.sha256()) {
            return Err(Error::Corrupt);
        }
        let object = BackupObject {
            key: source.as_str().to_owned(),
            bytes: upload.len(),
            sha256: digest(&bytes),
            destination_version: version.as_str().to_owned(),
        };
        let mut objects = self.objects.lock().map_err(|_| Error::Unavailable)?;
        match objects.get(source.as_str()) {
            Some(existing) if existing != &object => Err(Error::Corrupt),
            _ => {
                objects.insert(source.as_str().to_owned(), object);
                Ok(())
            }
        }
    }
}

#[async_trait]
impl ObjectStore for RecordingStore {
    async fn head(&self, key: &Key) -> jj_store_object::Result<Metadata> {
        self.inner.head(&self.mapped(key)?).await
    }

    async fn get(&self, key: &Key, range: Option<ByteRange>) -> jj_store_object::Result<Download> {
        self.inner.get(&self.mapped(key)?, range).await
    }

    async fn put(
        &self,
        key: &Key,
        condition: Condition,
        upload: &StagedUpload,
    ) -> jj_store_object::Result<WriteOutcome> {
        let mapped = self.mapped(key)?;
        let outcome = self.inner.put(&mapped, condition, upload).await?;
        match self.record(key, &mapped, upload).await {
            Ok(()) => Ok(outcome),
            Err(Error::Unavailable) if outcome == WriteOutcome::Unknown => Ok(outcome),
            Err(Error::Limit) => Err(jj_store_object::Error::Limit),
            Err(_) => Err(jj_store_object::Error::Response(
                "backup destination readback mismatch",
            )),
        }
    }
}

fn validate_inventory(value: &Inventory) -> Result<()> {
    if value.version != FORMAT
        || value.objects.is_empty()
        || value.objects.len() > MAX_OBJECTS
        || value.heads.is_empty()
        || value.manifest_digest.len() != 64
    {
        return Err(Error::Corrupt);
    }
    let mut previous: Option<&str> = None;
    for object in &value.objects {
        Key::new(object.key.clone()).map_err(|_| Error::Corrupt)?;
        if object.bytes == 0
            || object.sha256.len() != 64
            || object.destination_version.is_empty()
            || object.destination_version.len() > 1024
            || previous.is_some_and(|key| key >= object.key.as_str())
        {
            return Err(Error::Corrupt);
        }
        previous = Some(&object.key);
    }
    Ok(())
}

fn validate_inventory_for(value: &Inventory, certificate: &Certificate) -> Result<()> {
    validate_inventory(value)?;
    if value.target != certificate.target
        || value.repository != certificate.repository
        || value.epoch != certificate.epoch
        || value.position != certificate.position
        || value.heads != certificate.heads
        || value.manifest_digest != certificate.manifest_digest
    {
        return Err(Error::Corrupt);
    }
    Ok(())
}

fn validate_certificate(value: &Certificate, latest: &LatestVerified) -> Result<()> {
    if value.version != FORMAT
        || value.target != latest.target
        || value.repository != latest.repository
        || value.epoch != latest.epoch
        || value.position != latest.position
        || value.heads != latest.heads
        || value.manifest_digest != latest.manifest_digest
        || value.verified_at_millis != latest.verified_at_millis
        || value.inventory_sha256.len() != 64
        || !value.inventory_key.ends_with("/inventory.json")
    {
        return Err(Error::Corrupt);
    }
    Ok(())
}

fn validate_latest(
    value: &LatestVerified,
    target: &BackupIdentity,
    repository: m::RepositoryId,
) -> Result<()> {
    if value.version != FORMAT
        || &value.target != target
        || value.repository != repository
        || value.heads.is_empty()
        || value.manifest_digest.len() != 64
        || value.certificate_sha256.len() != 64
        || value.verified_at_millis <= 0
        || !value.certificate_key.ends_with("/certificate.json")
    {
        return Err(Error::Corrupt);
    }
    Ok(())
}

async fn put_immutable(
    store: &Arc<dyn ObjectStore>,
    key: &Key,
    bytes: &[u8],
    limit: u64,
) -> Result<()> {
    let upload = StagedUpload::from_bytes(bytes, limit).await?;
    match store.put(key, Condition::Absent, &upload).await? {
        WriteOutcome::Applied(_) => {}
        WriteOutcome::PreconditionFailed | WriteOutcome::Unknown => {
            let existing = read_bytes(store, key, limit).await?.0;
            if existing != bytes {
                return Err(Error::Corrupt);
            }
        }
    }
    let observed = read_bytes(store, key, limit).await?.0;
    if observed != bytes {
        return Err(Error::Corrupt);
    }
    Ok(())
}

async fn read_bytes(
    store: &Arc<dyn ObjectStore>,
    key: &Key,
    limit: u64,
) -> Result<(Vec<u8>, VersionToken)> {
    let download = store.get(key, None).await?;
    let version = download.metadata.version.clone();
    Ok((download.read_bounded(limit).await?, version))
}

fn encode<T: Serialize>(value: &T, limit: u64) -> Result<Vec<u8>> {
    let bytes = serde_json::to_vec(value).map_err(|_| Error::Invalid)?;
    if bytes.len() as u64 > limit {
        return Err(Error::Limit);
    }
    Ok(bytes)
}

fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    serde_json::from_slice(bytes).map_err(|_| Error::Corrupt)
}

fn digest(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}
