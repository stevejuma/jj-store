//! Private encrypted browser-session persistence outside repository authority.
use jj_store_http::BrowserSessions as BrowserSessionStore;
use jj_store_service::auth::BearerToken;
use ring::aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use std::{
    fs,
    io::Write as _,
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use zeroize::Zeroizing;

const LIFETIME: Duration = Duration::from_secs(7 * 24 * 60 * 60);
const MAX_SESSIONS: usize = 4096;

#[derive(Clone)]
pub(crate) struct BrowserSessions(Arc<Inner>);

struct Inner {
    root: PathBuf,
    key: Zeroizing<[u8; 32]>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    version: u32,
    expires_at: u64,
    nonce: String,
    ciphertext: String,
}

impl BrowserSessions {
    pub(crate) fn open(root: PathBuf) -> std::io::Result<Self> {
        private_directory(&root)?;
        private_directory(&root.join("sessions"))?;
        let key_path = root.join("key");
        let key = if key_path.exists() {
            let bytes = Zeroizing::new(read_private(&key_path, 32)?);
            let key = bytes
                .as_slice()
                .try_into()
                .map_err(|_| std::io::Error::other("invalid browser session key"))?;
            Zeroizing::new(key)
        } else {
            let mut key = Zeroizing::new([0_u8; 32]);
            getrandom::fill(&mut key[..])
                .map_err(|_| std::io::Error::other("browser session entropy unavailable"))?;
            write_new_private(&key_path, &key[..])?;
            key
        };
        Ok(Self(Arc::new(Inner { root, key })))
    }
}

#[async_trait::async_trait]
impl BrowserSessionStore for BrowserSessions {
    async fn create(&self, token: BearerToken) -> std::result::Result<String, ()> {
        let this = self.clone();
        tokio::task::spawn_blocking(move || this.create_sync(token))
            .await
            .map_err(|_| ())?
            .map_err(|_| ())
    }

    async fn resolve(&self, id: &str) -> Option<BearerToken> {
        let this = self.clone();
        let id = id.to_owned();
        tokio::task::spawn_blocking(move || this.resolve_sync(&id))
            .await
            .ok()
            .flatten()
    }

    async fn revoke(&self, id: &str) {
        let path = self.path(id);
        let _ = tokio::task::spawn_blocking(move || fs::remove_file(path)).await;
    }
}

impl BrowserSessions {
    fn path(&self, id: &str) -> PathBuf {
        let digest = Sha256::digest(id.as_bytes());
        self.0
            .root
            .join("sessions")
            .join(format!("{}.json", hex::encode(digest)))
    }

    fn create_sync(&self, token: BearerToken) -> std::io::Result<String> {
        if fs::read_dir(self.0.root.join("sessions"))?
            .take(MAX_SESSIONS)
            .count()
            >= MAX_SESSIONS
        {
            return Err(std::io::Error::other("browser session limit"));
        }
        let mut id = [0_u8; 32];
        let mut nonce = [0_u8; 12];
        getrandom::fill(&mut id)
            .and_then(|_| getrandom::fill(&mut nonce))
            .map_err(|_| std::io::Error::other("browser session entropy unavailable"))?;
        let id = hex::encode(id);
        let exposed = token.expose();
        let mut ciphertext = Zeroizing::new(exposed.as_bytes().to_vec());
        let key = LessSafeKey::new(
            UnboundKey::new(&AES_256_GCM, &self.0.key[..])
                .map_err(|_| std::io::Error::other("browser session key"))?,
        );
        key.seal_in_place_append_tag(
            Nonce::assume_unique_for_key(nonce),
            Aad::from(id.as_bytes()),
            &mut *ciphertext,
        )
        .map_err(|_| std::io::Error::other("browser session encryption"))?;
        let record = Record {
            version: 1,
            expires_at: now()?.saturating_add(LIFETIME.as_secs()),
            nonce: hex::encode(nonce),
            ciphertext: hex::encode(ciphertext.as_slice()),
        };
        let bytes = serde_json::to_vec(&record)
            .map_err(|_| std::io::Error::other("browser session serialization"))?;
        write_new_private(&self.path(&id), &bytes)?;
        Ok(id)
    }

    fn resolve_sync(&self, id: &str) -> Option<BearerToken> {
        if id.len() != 64 || id.bytes().any(|b| !b.is_ascii_hexdigit()) {
            return None;
        }
        let path = self.path(id);
        let bytes = read_private(&path, 8192).ok()?;
        let record: Record = serde_json::from_slice(&bytes).ok()?;
        if record.version != 1 || record.expires_at < now().ok()? {
            let _ = fs::remove_file(path);
            return None;
        }
        let nonce: [u8; 12] = hex::decode(record.nonce).ok()?.try_into().ok()?;
        let mut ciphertext = Zeroizing::new(hex::decode(record.ciphertext).ok()?);
        let key = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &self.0.key[..]).ok()?);
        let plaintext = key
            .open_in_place(
                Nonce::assume_unique_for_key(nonce),
                Aad::from(id.as_bytes()),
                ciphertext.as_mut_slice(),
            )
            .ok()?;
        let value = std::str::from_utf8(plaintext).ok()?;
        let token = BearerToken::parse(value).ok();
        token
    }
}

fn now() -> std::io::Result<u64> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_secs())
        .map_err(|_| std::io::Error::other("system clock before epoch"))
}

fn private_directory(path: &Path) -> std::io::Result<()> {
    fs::create_dir_all(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

fn write_new_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut options = fs::OpenOptions::new();
    options.create_new(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

fn read_private(path: &Path, limit: usize) -> std::io::Result<Vec<u8>> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.file_type().is_file() || metadata.len() > limit as u64 {
        return Err(std::io::Error::other("invalid browser session file"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        if metadata.permissions().mode() & 0o077 != 0 {
            return Err(std::io::Error::other("browser session file permissions"));
        }
    }
    fs::read(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn encrypted_session_survives_store_reopen_and_revocation() {
        let root = tempfile::tempdir().unwrap();
        let token = BearerToken::generate().unwrap();
        let expected = token.expose();
        let store = BrowserSessions::open(root.path().join("browser-sessions")).unwrap();
        let id = BrowserSessionStore::create(&store, token).await.unwrap();
        assert!(!String::from_utf8_lossy(&fs::read(store.path(&id)).unwrap()).contains(&*expected));
        drop(store);

        let reopened = BrowserSessions::open(root.path().join("browser-sessions")).unwrap();
        let resolved = BrowserSessionStore::resolve(&reopened, &id).await.unwrap();
        assert_eq!(resolved.expose().as_str(), expected.as_str());
        BrowserSessionStore::revoke(&reopened, &id).await;
        assert!(BrowserSessionStore::resolve(&reopened, &id).await.is_none());
    }

    #[tokio::test]
    async fn expired_and_tampered_session_records_fail_closed() {
        let root = tempfile::tempdir().unwrap();
        let store = BrowserSessions::open(root.path().join("browser-sessions")).unwrap();

        let expired = BrowserSessionStore::create(&store, BearerToken::generate().unwrap())
            .await
            .unwrap();
        let expired_path = store.path(&expired);
        let mut record: Record = serde_json::from_slice(&fs::read(&expired_path).unwrap()).unwrap();
        record.expires_at = 0;
        fs::write(&expired_path, serde_json::to_vec(&record).unwrap()).unwrap();
        assert!(
            BrowserSessionStore::resolve(&store, &expired)
                .await
                .is_none()
        );
        assert!(!expired_path.exists());

        let tampered = BrowserSessionStore::create(&store, BearerToken::generate().unwrap())
            .await
            .unwrap();
        let tampered_path = store.path(&tampered);
        let mut record: Record =
            serde_json::from_slice(&fs::read(&tampered_path).unwrap()).unwrap();
        let replacement = if record.ciphertext.ends_with('0') {
            '1'
        } else {
            '0'
        };
        record.ciphertext.pop();
        record.ciphertext.push(replacement);
        fs::write(&tampered_path, serde_json::to_vec(&record).unwrap()).unwrap();
        assert!(
            BrowserSessionStore::resolve(&store, &tampered)
                .await
                .is_none()
        );
    }
}
