//! Read-authorized native backup capture and restored-closure verification.
use crate::{auth::Permission, native::NativeSession};
use jj_store_adapters::backup::VerifiedRestorePoint;
use jj_store_jj::objects::NativeObjects;
use jj_store_object::ObjectStore;
use jj_store_wal::publication::{ManifestSnapshot, NativeCopyOutcome};
use std::sync::Arc;

impl NativeSession {
    /// Capture one checked manifest-selected closure without mutation authority.
    pub async fn copy_backup_to(
        &self,
        destination: Arc<dyn ObjectStore>,
        max_blob_bytes: u64,
    ) -> jj_store_wal::Result<NativeCopyOutcome> {
        self.principal(Permission::Read).await?;
        let objects = Arc::new(
            NativeObjects::new(destination.clone(), self.repository, max_blob_bytes)
                .map_err(|_| jj_store_wal::Error::Limit("backup native object limits"))?,
        );
        let copied = self
            .coordinator
            .copy_native_to(destination, objects, self.limits.inventory_nodes)
            .await?;
        self.principal(Permission::Read).await?;
        Ok(copied)
    }

    /// Reopen and verify the complete restored closure, then reauthorize access.
    pub async fn verify_backup_restore(
        &self,
        expected: &VerifiedRestorePoint,
    ) -> jj_store_wal::Result<ManifestSnapshot> {
        self.principal(Permission::Read).await?;
        if expected.repository != self.repository {
            return Err(jj_store_wal::Error::Corrupt("backup repository identity"));
        }
        let restored = self
            .coordinator
            .recover(self.limits.inventory_nodes)
            .await?;
        let manifest = restored.manifest();
        if manifest.epoch != expected.epoch
            || manifest.published.0 != expected.position
            || manifest.heads != expected.heads
            || restored.digest().to_string() != expected.manifest_digest
        {
            return Err(jj_store_wal::Error::Corrupt("backup restored closure"));
        }
        self.principal(Permission::Read).await?;
        Ok(restored)
    }
}
