use async_trait::async_trait;
use jj_store_adapters::backup::{BackupIdentity, Certificate, Inventory, Target};
use jj_store_model as m;
use jj_store_object::{
    ByteRange, Condition, Download, Key, Metadata, ObjectStore, StagedUpload, WriteOutcome,
    memory::MemoryStore,
};
use jj_store_wal::{
    self as wal,
    inventory::{DependencySource, InventoryError, Representation, SourceScope, VerifiedNode},
    publication::{
        Coordinator, DomainRequest, Limits, ManifestSnapshot, PublicationGuard, PublishOutcome,
        Request, SemanticKind, Snapshot, Transition,
    },
};
use sha2::{Digest as _, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, Mutex},
};

const REPOSITORY: m::RepositoryId = m::RepositoryId::new([1; 16]);

struct Permit;

#[async_trait]
impl PublicationGuard for Permit {
    async fn authorize(&self, _: &ManifestSnapshot, _: &Request) -> wal::Result<()> {
        Ok(())
    }

    async fn authorize_domain(&self, _: &ManifestSnapshot, _: &DomainRequest) -> wal::Result<()> {
        Ok(())
    }

    async fn validate_transition(
        &self,
        _: &ManifestSnapshot,
        _: &Request,
        _: &Snapshot,
    ) -> wal::Result<()> {
        Ok(())
    }
}

#[derive(Clone)]
struct StoredSource {
    store: Arc<dyn ObjectStore>,
    nodes: Arc<BTreeMap<m::ObjectKey, VerifiedNode>>,
}

#[async_trait]
impl DependencySource for StoredSource {
    fn scope(&self) -> SourceScope {
        SourceScope::new(REPOSITORY)
    }

    async fn load_verified(
        &self,
        key: m::ObjectKey,
        max_bytes: u64,
    ) -> wal::inventory::Result<VerifiedNode> {
        let expected = self
            .nodes
            .get(&key)
            .cloned()
            .ok_or_else(|| InventoryError::Source("missing fixture object".into()))?;
        if matches!(expected.representation, Representation::Virtual) {
            return Ok(expected);
        }
        let bytes = self
            .store
            .get(&Key::new(key.storage_path(REPOSITORY)).unwrap(), None)
            .await
            .map_err(|error| InventoryError::Source(error.to_string()))?
            .read_bounded(max_bytes)
            .await
            .map_err(|error| InventoryError::Source(error.to_string()))?;
        let actual = VerifiedNode {
            key,
            representation: Representation::Stored {
                envelope_digest: m::EnvelopeDigest::new(Sha256::digest(&bytes).into()),
                bytes: bytes.len() as u64,
            },
            dependencies: expected.dependencies.clone(),
        };
        if actual != expected {
            return Err(InventoryError::Source("fixture integrity mismatch".into()));
        }
        Ok(actual)
    }
}

#[derive(Default)]
struct TrackingStore {
    inner: MemoryStore,
    writes: Mutex<Vec<String>>,
}

#[async_trait]
impl ObjectStore for TrackingStore {
    async fn head(&self, key: &Key) -> jj_store_object::Result<Metadata> {
        self.inner.head(key).await
    }

    async fn get(&self, key: &Key, range: Option<ByteRange>) -> jj_store_object::Result<Download> {
        self.inner.get(key, range).await
    }

    async fn put(
        &self,
        key: &Key,
        condition: Condition,
        upload: &StagedUpload,
    ) -> jj_store_object::Result<WriteOutcome> {
        self.writes.lock().unwrap().push(key.as_str().to_owned());
        self.inner.put(key, condition, upload).await
    }
}

fn operation(byte: u8) -> m::OperationId {
    m::OperationId::new([byte; 64])
}

async fn fixture() -> (
    Coordinator,
    Arc<BTreeMap<m::ObjectKey, VerifiedNode>>,
    ManifestSnapshot,
) {
    let store: Arc<dyn ObjectStore> = Arc::new(MemoryStore::default());
    let mut nodes = BTreeMap::from([(
        m::ObjectKey::Operation(operation(0)),
        VerifiedNode {
            key: m::ObjectKey::Operation(operation(0)),
            representation: Representation::Virtual,
            dependencies: BTreeSet::new(),
        },
    )]);
    for byte in [1, 2] {
        let key = m::ObjectKey::Operation(operation(byte));
        let bytes = format!("verified operation {byte}").into_bytes();
        let upload = StagedUpload::from_bytes(&bytes, 1024).await.unwrap();
        store
            .put(
                &Key::new(key.storage_path(REPOSITORY)).unwrap(),
                Condition::Absent,
                &upload,
            )
            .await
            .unwrap();
        nodes.insert(
            key,
            VerifiedNode {
                key,
                representation: Representation::Stored {
                    envelope_digest: m::EnvelopeDigest::new(Sha256::digest(&bytes).into()),
                    bytes: bytes.len() as u64,
                },
                dependencies: BTreeSet::from([m::ObjectKey::Operation(operation(0))]),
            },
        );
    }
    let nodes = Arc::new(nodes);
    let coordinator = Coordinator::new(
        store.clone(),
        REPOSITORY,
        Arc::new(StoredSource {
            store,
            nodes: nodes.clone(),
        }),
        Arc::new(Permit),
        Limits::default(),
    )
    .unwrap();
    let initialized = coordinator
        .initialize(m::EpochId::new([2; 16]), b"backup fixture".to_vec())
        .await
        .unwrap();
    assert!(matches!(
        coordinator
            .publish(&Request {
                principal: m::PrincipalId::new([3; 16]),
                request_id: m::RequestId::new([4; 16]),
                publication_id: m::PublicationId::new([4; 16]),
                transition: Some(Transition::Strict {
                    expected: initialized.manifest().snapshot(),
                    heads: BTreeSet::from([operation(1), operation(2)]),
                }),
                settings: None,
                result: Vec::new(),
                kind: SemanticKind::HeadsNormalized,
            })
            .await
            .unwrap(),
        PublishOutcome::Committed(_)
    ));
    let snapshot = coordinator.recover(64).await.unwrap();
    (coordinator, nodes, snapshot)
}

fn target(store: Arc<dyn ObjectStore>) -> Target {
    Target::new(
        store,
        BackupIdentity::new(
            "r2",
            "https://account.r2.cloudflarestorage.com/",
            "jj-store-backup",
            "auto",
        )
        .unwrap(),
    )
}

async fn publish(
    source: &Coordinator,
    nodes: Arc<BTreeMap<m::ObjectKey, VerifiedNode>>,
    destination: Arc<dyn ObjectStore>,
) -> (Target, jj_store_adapters::backup::BackupOutcome) {
    let target = target(destination);
    let transfer = target
        .begin(REPOSITORY, "1800000000000-00112233", 1_800_000_000_000)
        .unwrap();
    let transfer_store = transfer.store();
    let copied = source
        .copy_native_to(
            transfer_store.clone(),
            Arc::new(StoredSource {
                store: transfer_store,
                nodes,
            }),
            64,
        )
        .await
        .unwrap();
    let outcome = target.finalize(transfer, &copied).await.unwrap();
    (target, outcome)
}

#[tokio::test]
async fn verified_backup_preserves_all_heads_and_restores_manifest_last() {
    let (source, nodes, snapshot) = fixture().await;
    let backup: Arc<dyn ObjectStore> = Arc::new(MemoryStore::default());
    let (target, backed_up) = publish(&source, nodes.clone(), backup).await;
    assert!(backed_up.latest_advanced);
    assert_eq!(backed_up.restore_point.heads, snapshot.manifest().heads);
    assert_eq!(
        target.latest(REPOSITORY).await.unwrap(),
        Some(backed_up.restore_point.clone())
    );

    let restored = Arc::new(TrackingStore::default());
    let restored_store: Arc<dyn ObjectStore> = restored.clone();
    let outcome = target
        .restore_latest(restored_store.clone(), REPOSITORY, 16 * 1024 * 1024)
        .await
        .unwrap();
    assert_eq!(outcome.restore_point, backed_up.restore_point);
    assert_eq!(outcome.objects, backed_up.objects);
    assert!(outcome.bytes > 0);
    assert!(
        restored
            .writes
            .lock()
            .unwrap()
            .last()
            .unwrap()
            .ends_with("/manifest.json")
    );
    let restored_source = Arc::new(StoredSource {
        store: restored_store.clone(),
        nodes,
    });
    let coordinator = Coordinator::new(
        restored_store,
        REPOSITORY,
        restored_source,
        Arc::new(Permit),
        Limits::default(),
    )
    .unwrap();
    let recovered = coordinator.recover(64).await.unwrap();
    assert_eq!(recovered.digest(), snapshot.digest());
    assert_eq!(recovered.manifest().heads, snapshot.manifest().heads);
}

#[tokio::test]
async fn restore_rejects_changed_object_version_before_manifest_publication() {
    let (source, nodes, snapshot) = fixture().await;
    let backup: Arc<dyn ObjectStore> = Arc::new(MemoryStore::default());
    let (target, outcome) = publish(&source, nodes, backup.clone()).await;
    let certificate = backup
        .get(
            &Key::new(outcome.restore_point.certificate_key).unwrap(),
            None,
        )
        .await
        .unwrap()
        .read_bounded(128 * 1024)
        .await
        .unwrap();
    let certificate: Certificate = serde_json::from_slice(&certificate).unwrap();
    let inventory = backup
        .get(&Key::new(certificate.inventory_key.clone()).unwrap(), None)
        .await
        .unwrap()
        .read_bounded(16 * 1024 * 1024)
        .await
        .unwrap();
    let inventory: Inventory = serde_json::from_slice(&inventory).unwrap();
    let object = inventory
        .objects
        .iter()
        .find(|object| !object.key.ends_with("/manifest.json"))
        .unwrap();
    let point = certificate
        .inventory_key
        .strip_suffix("/inventory.json")
        .unwrap();
    let key = Key::new(format!("{point}/objects/{}", object.key)).unwrap();
    let version = backup.head(&key).await.unwrap().version;
    backup
        .put(
            &key,
            Condition::Matches(version),
            &StagedUpload::from_bytes(b"changed", 1024).await.unwrap(),
        )
        .await
        .unwrap();
    let restored: Arc<dyn ObjectStore> = Arc::new(MemoryStore::default());
    assert_eq!(
        target
            .restore_latest(restored.clone(), REPOSITORY, 16 * 1024 * 1024)
            .await
            .unwrap_err(),
        jj_store_adapters::Error::Corrupt
    );
    assert!(matches!(
        restored
            .head(&Key::new(format!("repos/{REPOSITORY}/manifest.json")).unwrap())
            .await,
        Err(jj_store_object::Error::NotFound)
    ));
}
