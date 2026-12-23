//! Encrypted vault file backend (VAULT-002).
//!
//! Stores secrets in an encrypted file using `myterm-vault-format`. Opt-in only:
//! the store is created explicitly by the caller with a master password; there is
//! no plaintext fallback and no automatic creation.
//!
//! Crash-safety: writes go to a temp file in the same directory, are flushed and
//! fsynced, then atomically renamed over the target. A crash leaves either the
//! old or the new file readable.

use myterm_vault_format as vf;
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use zeroize::Zeroizing;

use crate::{Error, Result, Secret, SecretStore};

/// In-memory payload: credential id -> secret bytes.
#[derive(Default)]
struct Payload {
    items: BTreeMap<String, Vec<u8>>,
}

fn encode_payload(items: &BTreeMap<String, Vec<u8>>) -> Vec<u8> {
    // Simple length-prefixed binary format: count u32, then for each: id len u32 + id bytes + secret len u32 + secret bytes.
    let mut out = Vec::new();
    let count = items.len() as u32;
    out.extend_from_slice(&count.to_le_bytes());
    for (k, v) in items {
        let kb = k.as_bytes();
        out.extend_from_slice(&(kb.len() as u32).to_le_bytes());
        out.extend_from_slice(kb);
        out.extend_from_slice(&(v.len() as u32).to_le_bytes());
        out.extend_from_slice(v);
    }
    out
}

fn decode_payload(bytes: &[u8]) -> Result<Payload> {
    if bytes.is_empty() {
        return Ok(Payload::default());
    }
    let mut pos = 0usize;
    if bytes.len() < 4 {
        return Err(Error::Parse(PathBuf::new(), "truncated payload".into()));
    }
    let count = u32::from_le_bytes(bytes[pos..pos + 4].try_into().unwrap()) as usize;
    pos += 4;
    let mut items = BTreeMap::new();
    for _ in 0..count {
        if pos + 4 > bytes.len() {
            return Err(Error::Parse(PathBuf::new(), "truncated payload".into()));
        }
        let kl = u32::from_le_bytes(bytes[pos..pos + 4].try_into().unwrap()) as usize;
        pos += 4;
        if pos + kl > bytes.len() {
            return Err(Error::Parse(PathBuf::new(), "truncated payload".into()));
        }
        let key = String::from_utf8(bytes[pos..pos + kl].to_vec())
            .map_err(|_| Error::Parse(PathBuf::new(), "invalid utf8 key".into()))?;
        pos += kl;
        if pos + 4 > bytes.len() {
            return Err(Error::Parse(PathBuf::new(), "truncated payload".into()));
        }
        let vl = u32::from_le_bytes(bytes[pos..pos + 4].try_into().unwrap()) as usize;
        pos += 4;
        if pos + vl > bytes.len() {
            return Err(Error::Parse(PathBuf::new(), "truncated payload".into()));
        }
        let val = bytes[pos..pos + vl].to_vec();
        pos += vl;
        items.insert(key, val);
    }
    Ok(Payload { items })
}

/// A SecretStore backed by an encrypted vault file.
pub struct VaultFileStore {
    path: PathBuf,
    password: Zeroizing<String>,
    lock: Mutex<()>,
}

impl VaultFileStore {
    /// Create a new vault file at `path` with the given master password.
    /// Fails if the file already exists (opt-in: caller decides).
    pub fn create(path: PathBuf, password: &str) -> Result<Self> {
        if path.exists() {
            return Err(Error::Invalid("vault file already exists".into()));
        }
        let mut rng = vf::OsRng;
        let params =
            vf::KdfParams::for_total_memory(64 * 1024 * 1024).calibrated(vf::CALIBRATION_TARGET);
        let (bytes, _unlocked) =
            vf::create(password, params, &mut rng).map_err(|e| Error::Backend(e.to_string()))?;
        atomic_write(&path, &bytes)?;
        set_permissions(&path);
        Ok(Self {
            path,
            password: Zeroizing::new(password.to_string()),
            lock: Mutex::new(()),
        })
    }

    /// Open an existing vault file with the master password.
    pub fn open(path: PathBuf, password: &str) -> Result<Self> {
        if !path.exists() {
            return Err(Error::NotFound(path.display().to_string()));
        }
        let bytes = fs::read(&path).map_err(|e| Error::Io(path.clone(), e))?;
        let (_unlocked, _payload) =
            vf::open(&bytes, password).map_err(|e| Error::Backend(e.to_string()))?;
        Ok(Self {
            path,
            password: Zeroizing::new(password.to_string()),
            lock: Mutex::new(()),
        })
    }

    fn load_unlocked(&self) -> Result<(vf::Unlocked, Payload)> {
        let bytes = fs::read(&self.path).map_err(|e| Error::Io(self.path.clone(), e))?;
        let (unlocked, payload_bytes) =
            vf::open(&bytes, &self.password).map_err(|e| Error::Backend(e.to_string()))?;
        let payload = decode_payload(payload_bytes.as_bytes())?;
        Ok((unlocked, payload))
    }

    fn save(&self, unlocked: &mut vf::Unlocked, payload: &Payload) -> Result<()> {
        let bytes = encode_payload(&payload.items);
        let file_bytes = unlocked
            .seal(&bytes, &mut vf::OsRng)
            .map_err(|e| Error::Backend(e.to_string()))?;
        atomic_write(&self.path, &file_bytes)?;
        set_permissions(&self.path);
        Ok(())
    }
}

impl SecretStore for VaultFileStore {
    fn get(&self, id: &str) -> Result<Option<Secret>> {
        crate::check_id(id)?;
        let _g = self.lock.lock().unwrap_or_else(|p| p.into_inner());
        let (_u, payload) = self.load_unlocked()?;
        Ok(payload.items.get(id).map(|v| Secret::from_slice(v)))
    }

    fn set(&self, id: &str, secret: &Secret) -> Result<()> {
        crate::check_id(id)?;
        crate::check_secret(secret)?;
        let _g = self.lock.lock().unwrap_or_else(|p| p.into_inner());
        let (mut u, mut payload) = self.load_unlocked()?;
        payload
            .items
            .insert(id.to_string(), secret.expose().to_vec());
        self.save(&mut u, &payload)
    }

    fn delete(&self, id: &str) -> Result<bool> {
        crate::check_id(id)?;
        let _g = self.lock.lock().unwrap_or_else(|p| p.into_inner());
        let (mut u, mut payload) = self.load_unlocked()?;
        let removed = payload.items.remove(id).is_some();
        if removed {
            self.save(&mut u, &payload)?;
        }
        Ok(removed)
    }
}

fn atomic_write(path: &Path, data: &[u8]) -> Result<()> {
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    let tmp = dir.join(format!(
        ".{}.tmp-{}",
        path.file_name().unwrap_or_default().to_string_lossy(),
        std::process::id()
    ));
    {
        let mut f = fs::File::create(&tmp).map_err(|e| Error::Io(tmp.clone(), e))?;
        f.write_all(data).map_err(|e| Error::Io(tmp.clone(), e))?;
        f.sync_all().map_err(|e| Error::Io(tmp.clone(), e))?;
    }
    fs::rename(&tmp, path).map_err(|e| Error::Io(path.to_path_buf(), e))?;
    Ok(())
}

#[cfg(unix)]
fn set_permissions(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
}

#[cfg(not(unix))]
fn set_permissions(_path: &Path) {
    // Windows: rely on default ACL of user profile; full ACL hardening left to OS.
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn round_trip() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("vault.vault");
        let store = VaultFileStore::create(path.clone(), "pw").unwrap();
        store
            .set("c1", &crate::Secret::from_slice(b"secret1"))
            .unwrap();
        assert_eq!(store.get("c1").unwrap().unwrap().expose(), b"secret1");
        // reopen
        let store2 = VaultFileStore::open(path, "pw").unwrap();
        assert_eq!(store2.get("c1").unwrap().unwrap().expose(), b"secret1");
    }

    #[test]
    fn wrong_password_fails() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("vault.vault");
        VaultFileStore::create(path.clone(), "pw").unwrap();
        assert!(VaultFileStore::open(path, "wrong").is_err());
    }

    #[test]
    fn tampered_file_fails() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("vault.vault");
        let store = VaultFileStore::create(path.clone(), "pw").unwrap();
        store
            .set("c1", &crate::Secret::from_slice(b"secret1"))
            .unwrap();
        // flip a byte
        let mut bytes = std::fs::read(&path).unwrap();
        if let Some(b) = bytes.last_mut() {
            *b ^= 1;
        }
        std::fs::write(&path, &bytes).unwrap();
        let store2 = VaultFileStore::open(path, "pw");
        // open may succeed structurally but get should fail
        if let Ok(s) = store2 {
            assert!(s.get("c1").is_err());
        }
    }
}
