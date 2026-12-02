//! Private encrypted browser-session persistence outside repository authority.
use jj_store_http::{
    BrowserSessions as BrowserSessionStore, PasskeyChallenge, PasskeyError, PasskeySummary,
};
use jj_store_service::auth::BearerToken;
use ring::aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::Write as _,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tempfile::NamedTempFile;
use webauthn_rs::prelude::{
    Passkey, PasskeyAuthentication, PasskeyRegistration, PublicKeyCredential,
    RegisterPublicKeyCredential, Url, Uuid, Webauthn, WebauthnBuilder,
};
use zeroize::Zeroizing;

const LIFETIME: Duration = Duration::from_secs(7 * 24 * 60 * 60);
const CEREMONY_LIFETIME: Duration = Duration::from_secs(5 * 60);
const MAX_SESSIONS: usize = 4096;
const MAX_PASSKEYS: usize = 128;
const MAX_CEREMONIES: usize = 128;
const MAX_PASSKEY_RECORD: usize = 128 * 1024;
const MAX_LABEL_BYTES: usize = 80;

#[derive(Clone)]
pub(crate) struct BrowserSessions(Arc<Inner>);

struct Inner {
    root: PathBuf,
    key: Zeroizing<[u8; 32]>,
    webauthn: Option<Webauthn>,
    ceremonies: Mutex<BTreeMap<String, Ceremony>>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SessionRecord {
    version: u32,
    expires_at: u64,
    nonce: String,
    ciphertext: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PasskeyRecord {
    version: u32,
    id: String,
    label: String,
    created_at: u64,
    token_id: jj_store_model::TokenId,
    passkey: Passkey,
    nonce: String,
    ciphertext: String,
}

enum Ceremony {
    Registration {
        expires_at: u64,
        token: BearerToken,
        label: String,
        state: PasskeyRegistration,
    },
    Authentication {
        expires_at: u64,
        state: PasskeyAuthentication,
    },
}

impl Ceremony {
    fn expires_at(&self) -> u64 {
        match self {
            Self::Registration { expires_at, .. } | Self::Authentication { expires_at, .. } => {
                *expires_at
            }
        }
    }
}

impl BrowserSessions {
    pub(crate) fn open(root: PathBuf, origin: &str) -> std::io::Result<Self> {
        private_directory(&root)?;
        private_directory(&root.join("sessions"))?;
        private_directory(&root.join("passkeys"))?;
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
        Ok(Self(Arc::new(Inner {
            root,
            key,
            webauthn: webauthn(origin)?,
            ceremonies: Mutex::new(BTreeMap::new()),
        })))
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

    fn passkeys_supported(&self) -> bool {
        self.0.webauthn.is_some()
    }

    async fn start_passkey_authentication(
        &self,
    ) -> std::result::Result<PasskeyChallenge, PasskeyError> {
        let this = self.clone();
        tokio::task::spawn_blocking(move || this.start_authentication_sync())
            .await
            .map_err(|_| PasskeyError::Unavailable)?
    }

    async fn finish_passkey_authentication(
        &self,
        ceremony_id: String,
        credential: serde_json::Value,
    ) -> std::result::Result<BearerToken, PasskeyError> {
        let this = self.clone();
        tokio::task::spawn_blocking(move || {
            this.finish_authentication_sync(&ceremony_id, credential)
        })
        .await
        .map_err(|_| PasskeyError::Unavailable)?
    }

    async fn list_passkeys(
        &self,
        token: &BearerToken,
    ) -> std::result::Result<Vec<PasskeySummary>, PasskeyError> {
        let this = self.clone();
        let token_id = token.id();
        tokio::task::spawn_blocking(move || this.list_passkeys_sync(token_id))
            .await
            .map_err(|_| PasskeyError::Unavailable)?
    }

    async fn start_passkey_registration(
        &self,
        token: BearerToken,
        label: String,
    ) -> std::result::Result<PasskeyChallenge, PasskeyError> {
        let this = self.clone();
        tokio::task::spawn_blocking(move || this.start_registration_sync(token, label))
            .await
            .map_err(|_| PasskeyError::Unavailable)?
    }

    async fn finish_passkey_registration(
        &self,
        token: &BearerToken,
        ceremony_id: String,
        credential: serde_json::Value,
    ) -> std::result::Result<PasskeySummary, PasskeyError> {
        let this = self.clone();
        let token_id = token.id();
        tokio::task::spawn_blocking(move || {
            this.finish_registration_sync(token_id, &ceremony_id, credential)
        })
        .await
        .map_err(|_| PasskeyError::Unavailable)?
    }

    async fn revoke_passkey(
        &self,
        token: &BearerToken,
        id: String,
    ) -> std::result::Result<(), PasskeyError> {
        let this = self.clone();
        let token_id = token.id();
        tokio::task::spawn_blocking(move || this.revoke_passkey_sync(token_id, &id))
            .await
            .map_err(|_| PasskeyError::Unavailable)?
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
        let record = SessionRecord {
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
        let record: SessionRecord = serde_json::from_slice(&bytes).ok()?;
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
        BearerToken::parse(value).ok()
    }

    fn webauthn(&self) -> std::result::Result<&Webauthn, PasskeyError> {
        self.0.webauthn.as_ref().ok_or(PasskeyError::Unsupported)
    }

    fn start_registration_sync(
        &self,
        token: BearerToken,
        label: String,
    ) -> std::result::Result<PasskeyChallenge, PasskeyError> {
        let label = label.trim().to_owned();
        if label.is_empty() || label.len() > MAX_LABEL_BYTES || label.chars().any(char::is_control)
        {
            return Err(PasskeyError::Invalid);
        }
        let records = self.passkey_records()?;
        if records.len() >= MAX_PASSKEYS {
            return Err(PasskeyError::Limit);
        }
        let exclude = records
            .iter()
            .filter(|record| record.token_id == token.id())
            .map(|record| record.passkey.cred_id().clone())
            .collect::<Vec<_>>();
        let token_name = token.id().to_string();
        let (challenge, state) = self
            .webauthn()?
            .start_passkey_registration(
                Uuid::from_bytes(*token.id().as_bytes()),
                &token_name,
                "jj-store",
                (!exclude.is_empty()).then_some(exclude),
            )
            .map_err(|_| PasskeyError::Unavailable)?;
        let ceremony_id = self.insert_ceremony(Ceremony::Registration {
            expires_at: passkey_now()?.saturating_add(CEREMONY_LIFETIME.as_secs()),
            token,
            label,
            state,
        })?;
        Ok(PasskeyChallenge {
            ceremony_id,
            public_key: serde_json::to_value(challenge).map_err(|_| PasskeyError::Unavailable)?,
        })
    }

    fn finish_registration_sync(
        &self,
        token_id: jj_store_model::TokenId,
        ceremony_id: &str,
        credential: serde_json::Value,
    ) -> std::result::Result<PasskeySummary, PasskeyError> {
        let ceremony = self.take_ceremony(ceremony_id)?;
        let Ceremony::Registration {
            token,
            label,
            state,
            ..
        } = ceremony
        else {
            return Err(PasskeyError::Invalid);
        };
        if token.id() != token_id {
            return Err(PasskeyError::Invalid);
        }
        let credential: RegisterPublicKeyCredential =
            serde_json::from_value(credential).map_err(|_| PasskeyError::Invalid)?;
        let passkey = self
            .webauthn()?
            .finish_passkey_registration(&credential, &state)
            .map_err(|_| PasskeyError::Invalid)?;
        let id = passkey_id(&passkey)?;
        if self
            .passkey_records()?
            .iter()
            .any(|record| record.id == id || record.passkey.cred_id() == passkey.cred_id())
        {
            return Err(PasskeyError::Conflict);
        }
        let created_at = passkey_now()?;
        let (nonce, ciphertext) = self.encrypt_passkey_token(&id, &token)?;
        let record = PasskeyRecord {
            version: 1,
            id: id.clone(),
            label: label.clone(),
            created_at,
            token_id,
            passkey,
            nonce,
            ciphertext,
        };
        self.write_passkey(&record, false)?;
        Ok(PasskeySummary {
            id,
            label,
            created_at,
        })
    }

    fn start_authentication_sync(&self) -> std::result::Result<PasskeyChallenge, PasskeyError> {
        let records = self.passkey_records()?;
        if records.is_empty() {
            return Err(PasskeyError::NotFound);
        }
        let passkeys = records
            .into_iter()
            .map(|record| record.passkey)
            .collect::<Vec<_>>();
        let (challenge, state) = self
            .webauthn()?
            .start_passkey_authentication(&passkeys)
            .map_err(|_| PasskeyError::Unavailable)?;
        let ceremony_id = self.insert_ceremony(Ceremony::Authentication {
            expires_at: passkey_now()?.saturating_add(CEREMONY_LIFETIME.as_secs()),
            state,
        })?;
        Ok(PasskeyChallenge {
            ceremony_id,
            public_key: serde_json::to_value(challenge).map_err(|_| PasskeyError::Unavailable)?,
        })
    }

    fn finish_authentication_sync(
        &self,
        ceremony_id: &str,
        credential: serde_json::Value,
    ) -> std::result::Result<BearerToken, PasskeyError> {
        let ceremony = self.take_ceremony(ceremony_id)?;
        let Ceremony::Authentication { state, .. } = ceremony else {
            return Err(PasskeyError::Invalid);
        };
        let credential: PublicKeyCredential =
            serde_json::from_value(credential).map_err(|_| PasskeyError::Invalid)?;
        let result = self
            .webauthn()?
            .finish_passkey_authentication(&credential, &state)
            .map_err(|_| PasskeyError::Invalid)?;
        let mut records = self.passkey_records()?;
        let record = records
            .iter_mut()
            .find(|record| record.passkey.cred_id() == result.cred_id())
            .ok_or(PasskeyError::Invalid)?;
        let token = self.decrypt_passkey_token(record)?;
        if record.passkey.update_credential(&result) == Some(true) {
            self.write_passkey(record, true)?;
        }
        Ok(token)
    }

    fn list_passkeys_sync(
        &self,
        token_id: jj_store_model::TokenId,
    ) -> std::result::Result<Vec<PasskeySummary>, PasskeyError> {
        self.webauthn()?;
        let mut passkeys = self
            .passkey_records()?
            .into_iter()
            .filter(|record| record.token_id == token_id)
            .map(|record| PasskeySummary {
                id: record.id,
                label: record.label,
                created_at: record.created_at,
            })
            .collect::<Vec<_>>();
        passkeys.sort_by(|left, right| {
            left.created_at
                .cmp(&right.created_at)
                .then_with(|| left.id.cmp(&right.id))
        });
        Ok(passkeys)
    }

    fn revoke_passkey_sync(
        &self,
        token_id: jj_store_model::TokenId,
        id: &str,
    ) -> std::result::Result<(), PasskeyError> {
        self.webauthn()?;
        validate_hex_id(id)?;
        let record = self.read_passkey(&self.passkey_path(id))?;
        if record.token_id != token_id {
            return Err(PasskeyError::NotFound);
        }
        fs::remove_file(self.passkey_path(id)).map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                PasskeyError::NotFound
            } else {
                PasskeyError::Unavailable
            }
        })?;
        sync_directory(&self.0.root.join("passkeys"))?;
        Ok(())
    }

    fn insert_ceremony(&self, ceremony: Ceremony) -> std::result::Result<String, PasskeyError> {
        let current = passkey_now()?;
        let mut ceremonies = self
            .0
            .ceremonies
            .lock()
            .map_err(|_| PasskeyError::Unavailable)?;
        ceremonies.retain(|_, value| value.expires_at() >= current);
        if ceremonies.len() >= MAX_CEREMONIES {
            return Err(PasskeyError::Limit);
        }
        let mut ceremony = Some(ceremony);
        for _ in 0..4 {
            let mut id = [0_u8; 32];
            getrandom::fill(&mut id).map_err(|_| PasskeyError::Unavailable)?;
            let id = hex::encode(id);
            if !ceremonies.contains_key(&id) {
                ceremonies.insert(
                    id.clone(),
                    ceremony.take().expect("ceremony inserted only once"),
                );
                return Ok(id);
            }
        }
        Err(PasskeyError::Unavailable)
    }

    fn take_ceremony(&self, id: &str) -> std::result::Result<Ceremony, PasskeyError> {
        validate_hex_id(id)?;
        let current = passkey_now()?;
        let ceremony = self
            .0
            .ceremonies
            .lock()
            .map_err(|_| PasskeyError::Unavailable)?
            .remove(id)
            .ok_or(PasskeyError::Invalid)?;
        if ceremony.expires_at() < current {
            return Err(PasskeyError::Invalid);
        }
        Ok(ceremony)
    }

    fn passkey_path(&self, id: &str) -> PathBuf {
        self.0.root.join("passkeys").join(format!("{id}.json"))
    }

    fn passkey_records(&self) -> std::result::Result<Vec<PasskeyRecord>, PasskeyError> {
        let entries =
            fs::read_dir(self.0.root.join("passkeys")).map_err(|_| PasskeyError::Unavailable)?;
        let mut records = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|_| PasskeyError::Unavailable)?;
            if entry
                .file_type()
                .map_err(|_| PasskeyError::Unavailable)?
                .is_file()
                && entry.path().extension().and_then(|value| value.to_str()) == Some("json")
            {
                if records.len() >= MAX_PASSKEYS {
                    return Err(PasskeyError::Limit);
                }
                records.push(self.read_passkey(&entry.path())?);
            }
        }
        Ok(records)
    }

    fn read_passkey(&self, path: &Path) -> std::result::Result<PasskeyRecord, PasskeyError> {
        let bytes = read_private(path, MAX_PASSKEY_RECORD).map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                PasskeyError::NotFound
            } else {
                PasskeyError::Unavailable
            }
        })?;
        let record: PasskeyRecord =
            serde_json::from_slice(&bytes).map_err(|_| PasskeyError::Unavailable)?;
        let filename = path
            .file_stem()
            .and_then(|value| value.to_str())
            .ok_or(PasskeyError::Unavailable)?;
        if record.version != 1
            || record.id != filename
            || passkey_id(&record.passkey)? != record.id
            || record.label.is_empty()
            || record.label.len() > MAX_LABEL_BYTES
            || record.label.chars().any(char::is_control)
        {
            return Err(PasskeyError::Unavailable);
        }
        Ok(record)
    }

    fn write_passkey(
        &self,
        record: &PasskeyRecord,
        replace: bool,
    ) -> std::result::Result<(), PasskeyError> {
        let directory = self.0.root.join("passkeys");
        let bytes = serde_json::to_vec(record).map_err(|_| PasskeyError::Unavailable)?;
        if bytes.len() > MAX_PASSKEY_RECORD {
            return Err(PasskeyError::Limit);
        }
        let mut temp = NamedTempFile::new_in(&directory).map_err(|_| PasskeyError::Unavailable)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            temp.as_file()
                .set_permissions(fs::Permissions::from_mode(0o600))
                .map_err(|_| PasskeyError::Unavailable)?;
        }
        temp.write_all(&bytes)
            .and_then(|_| temp.as_file().sync_all())
            .map_err(|_| PasskeyError::Unavailable)?;
        let path = self.passkey_path(&record.id);
        if replace {
            temp.persist(path).map_err(|_| PasskeyError::Unavailable)?;
        } else {
            temp.persist_noclobber(path).map_err(|error| {
                if error.error.kind() == std::io::ErrorKind::AlreadyExists {
                    PasskeyError::Conflict
                } else {
                    PasskeyError::Unavailable
                }
            })?;
        }
        sync_directory(&directory)
    }

    fn encrypt_passkey_token(
        &self,
        id: &str,
        token: &BearerToken,
    ) -> std::result::Result<(String, String), PasskeyError> {
        let mut nonce = [0_u8; 12];
        getrandom::fill(&mut nonce).map_err(|_| PasskeyError::Unavailable)?;
        let exposed = token.expose();
        let mut ciphertext = Zeroizing::new(exposed.as_bytes().to_vec());
        let key = LessSafeKey::new(
            UnboundKey::new(&AES_256_GCM, &self.0.key[..])
                .map_err(|_| PasskeyError::Unavailable)?,
        );
        key.seal_in_place_append_tag(
            Nonce::assume_unique_for_key(nonce),
            Aad::from(passkey_aad(id)),
            &mut *ciphertext,
        )
        .map_err(|_| PasskeyError::Unavailable)?;
        Ok((hex::encode(nonce), hex::encode(ciphertext.as_slice())))
    }

    fn decrypt_passkey_token(
        &self,
        record: &PasskeyRecord,
    ) -> std::result::Result<BearerToken, PasskeyError> {
        let nonce: [u8; 12] = hex::decode(&record.nonce)
            .map_err(|_| PasskeyError::Unavailable)?
            .try_into()
            .map_err(|_| PasskeyError::Unavailable)?;
        let mut ciphertext =
            Zeroizing::new(hex::decode(&record.ciphertext).map_err(|_| PasskeyError::Unavailable)?);
        let key = LessSafeKey::new(
            UnboundKey::new(&AES_256_GCM, &self.0.key[..])
                .map_err(|_| PasskeyError::Unavailable)?,
        );
        let plaintext = key
            .open_in_place(
                Nonce::assume_unique_for_key(nonce),
                Aad::from(passkey_aad(&record.id)),
                ciphertext.as_mut_slice(),
            )
            .map_err(|_| PasskeyError::Unavailable)?;
        let token = BearerToken::parse(
            std::str::from_utf8(plaintext).map_err(|_| PasskeyError::Unavailable)?,
        )
        .map_err(|_| PasskeyError::Unavailable)?;
        if token.id() != record.token_id {
            return Err(PasskeyError::Unavailable);
        }
        Ok(token)
    }
}

fn webauthn(origin: &str) -> std::io::Result<Option<Webauthn>> {
    let origin = Url::parse(origin).map_err(|_| std::io::Error::other("invalid public origin"))?;
    let domain = origin.domain();
    let secure = origin.scheme() == "https";
    let local = origin.scheme() == "http" && domain == Some("localhost");
    if !secure && !local {
        return Ok(None);
    }
    let Some(rp_id) = domain else {
        return Ok(None);
    };
    WebauthnBuilder::new(rp_id, &origin)
        .and_then(|builder| builder.rp_name("jj-store").build())
        .map(Some)
        .map_err(|_| std::io::Error::other("invalid passkey public origin"))
}

fn passkey_id(passkey: &Passkey) -> std::result::Result<String, PasskeyError> {
    let credential =
        serde_json::to_vec(passkey.cred_id()).map_err(|_| PasskeyError::Unavailable)?;
    Ok(hex::encode(Sha256::digest(credential)))
}

fn passkey_aad(id: &str) -> Vec<u8> {
    let mut aad = b"jj-store/passkey/v1/".to_vec();
    aad.extend_from_slice(id.as_bytes());
    aad
}

fn validate_hex_id(id: &str) -> std::result::Result<(), PasskeyError> {
    if id.len() != 64
        || id
            .bytes()
            .any(|value| !value.is_ascii_digit() && !(b'a'..=b'f').contains(&value))
    {
        return Err(PasskeyError::Invalid);
    }
    Ok(())
}

fn passkey_now() -> std::result::Result<u64, PasskeyError> {
    now().map_err(|_| PasskeyError::Unavailable)
}

fn sync_directory(path: &Path) -> std::result::Result<(), PasskeyError> {
    fs::File::open(path)
        .and_then(|directory| directory.sync_all())
        .map_err(|_| PasskeyError::Unavailable)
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
    use webauthn_authenticator_rs::{WebauthnAuthenticator as _, softpasskey::SoftPasskey};
    use webauthn_rs::prelude::{CreationChallengeResponse, RequestChallengeResponse};

    const ORIGIN: &str = "https://jj.ju.ma";

    #[tokio::test]
    async fn encrypted_session_survives_store_reopen_and_revocation() {
        let root = tempfile::tempdir().unwrap();
        let token = BearerToken::generate().unwrap();
        let expected = token.expose();
        let store = BrowserSessions::open(root.path().join("browser-sessions"), ORIGIN).unwrap();
        let id = BrowserSessionStore::create(&store, token).await.unwrap();
        assert!(!String::from_utf8_lossy(&fs::read(store.path(&id)).unwrap()).contains(&*expected));
        drop(store);

        let reopened = BrowserSessions::open(root.path().join("browser-sessions"), ORIGIN).unwrap();
        let resolved = BrowserSessionStore::resolve(&reopened, &id).await.unwrap();
        assert_eq!(resolved.expose().as_str(), expected.as_str());
        BrowserSessionStore::revoke(&reopened, &id).await;
        assert!(BrowserSessionStore::resolve(&reopened, &id).await.is_none());
    }

    #[tokio::test]
    async fn expired_and_tampered_session_records_fail_closed() {
        let root = tempfile::tempdir().unwrap();
        let store = BrowserSessions::open(root.path().join("browser-sessions"), ORIGIN).unwrap();

        let expired = BrowserSessionStore::create(&store, BearerToken::generate().unwrap())
            .await
            .unwrap();
        let expired_path = store.path(&expired);
        let mut record: SessionRecord =
            serde_json::from_slice(&fs::read(&expired_path).unwrap()).unwrap();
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
        let mut record: SessionRecord =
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

    #[test]
    fn passkeys_require_https_or_localhost_without_blocking_token_sessions() {
        let root = tempfile::tempdir().unwrap();
        let insecure =
            BrowserSessions::open(root.path().join("insecure"), "http://store.example.test")
                .unwrap();
        assert!(!BrowserSessionStore::passkeys_supported(&insecure));

        let localhost =
            BrowserSessions::open(root.path().join("local"), "http://localhost:7443").unwrap();
        assert!(BrowserSessionStore::passkeys_supported(&localhost));
    }

    #[tokio::test]
    async fn passkey_registration_authentication_reopen_and_revocation() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("browser-sessions");
        let token = BearerToken::generate().unwrap();
        let expected = token.expose();
        let store = BrowserSessions::open(path.clone(), ORIGIN).unwrap();
        let start = BrowserSessionStore::start_passkey_registration(
            &store,
            token.clone(),
            "MacBook Touch ID".into(),
        )
        .await
        .unwrap();
        let challenge: CreationChallengeResponse =
            serde_json::from_value(start.public_key).unwrap();
        let mut authenticator = SoftPasskey::new(true);
        let credential = authenticator
            .do_registration(Url::parse(ORIGIN).unwrap(), challenge)
            .unwrap();
        let registered = BrowserSessionStore::finish_passkey_registration(
            &store,
            &token,
            start.ceremony_id,
            serde_json::to_value(credential).unwrap(),
        )
        .await
        .unwrap();
        assert_eq!(registered.label, "MacBook Touch ID");
        let bytes = fs::read(store.passkey_path(&registered.id)).unwrap();
        assert!(!String::from_utf8_lossy(&bytes).contains(&*expected));
        drop(store);

        let reopened = BrowserSessions::open(path, ORIGIN).unwrap();
        assert_eq!(
            BrowserSessionStore::list_passkeys(&reopened, &token)
                .await
                .unwrap()
                .len(),
            1
        );
        let start = BrowserSessionStore::start_passkey_authentication(&reopened)
            .await
            .unwrap();
        let challenge: RequestChallengeResponse = serde_json::from_value(start.public_key).unwrap();
        let credential = authenticator
            .do_authentication(Url::parse(ORIGIN).unwrap(), challenge)
            .unwrap();
        let resolved = BrowserSessionStore::finish_passkey_authentication(
            &reopened,
            start.ceremony_id.clone(),
            serde_json::to_value(credential).unwrap(),
        )
        .await
        .unwrap();
        assert_eq!(resolved.expose().as_str(), expected.as_str());
        assert!(
            matches!(
                BrowserSessionStore::finish_passkey_authentication(
                    &reopened,
                    start.ceremony_id,
                    serde_json::json!({}),
                )
                .await,
                Err(PasskeyError::Invalid)
            ),
            "a ceremony is single-use"
        );

        BrowserSessionStore::revoke_passkey(&reopened, &token, registered.id)
            .await
            .unwrap();
        assert!(
            BrowserSessionStore::list_passkeys(&reopened, &token)
                .await
                .unwrap()
                .is_empty()
        );
        assert!(matches!(
            BrowserSessionStore::start_passkey_authentication(&reopened).await,
            Err(PasskeyError::NotFound)
        ));
    }
}
