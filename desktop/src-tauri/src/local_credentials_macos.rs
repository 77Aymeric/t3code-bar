use bar_core::{
    connection::{
        credentials::{CredentialScope, CredentialStore as RemoteCredentialStore},
        ConnectionError as RemoteConnectionError,
    },
    limits::{self, ConnectionError as LocalConnectionError, Credential},
};
use std::{
    fs,
    io::Write,
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
    sync::Mutex,
};
use zeroize::Zeroizing;

fn credentials_root() -> Result<PathBuf, ()> {
    let home = std::env::var_os("HOME").filter(|value| !value.is_empty()).ok_or(())?;
    Ok(PathBuf::from(home)
        .join("Library")
        .join("Application Support")
        .join("com.t3code.bar.tauri")
        .join("credentials"))
}

fn ensure_private_dir(dir: &Path) -> Result<(), ()> {
    fs::create_dir_all(dir).map_err(|_| ())?;
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).map_err(|_| ())?;
    Ok(())
}

fn write_private_file(path: &Path, bytes: &[u8]) -> Result<(), ()> {
    let parent = path.parent().ok_or(())?;
    ensure_private_dir(parent)?;
    let tmp = parent.join(format!(
        ".{}.tmp.{}",
        path.file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("cred"),
        uuid::Uuid::new_v4()
    ));
    let write_result = (|| -> std::io::Result<()> {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600))?;
        fs::rename(&tmp, path)?;
        Ok(())
    })();
    if write_result.is_err() {
        let _ = fs::remove_file(&tmp);
        return Err(());
    }
    Ok(())
}

/// Private `0600` file-backed credential store for Bar's own local T3 Code
/// pairing grant on macOS. Avoids repeated macOS Keychain prompts across
/// local rebuilds while keeping credentials strictly out of logs and UI.
pub struct LocalPairingFileStore {
    path: PathBuf,
    gate: Mutex<()>,
}

impl LocalPairingFileStore {
    pub fn production() -> Result<Self, LocalConnectionError> {
        let root = credentials_root().map_err(|_| LocalConnectionError::Storage)?;
        Ok(Self::at_path(root.join("local-pairing.json")))
    }

    pub fn at_path(path: PathBuf) -> Self {
        Self {
            path,
            gate: Mutex::new(()),
        }
    }
}

impl limits::CredentialStore for LocalPairingFileStore {
    fn load(&self) -> Result<Option<Credential>, LocalConnectionError> {
        let _guard = self.gate.lock().map_err(|_| LocalConnectionError::Storage)?;
        match fs::read(&self.path) {
            Ok(bytes) => {
                let bytes = Zeroizing::new(bytes);
                serde_json::from_slice(&bytes)
                    .map(Some)
                    .map_err(|_| LocalConnectionError::Storage)
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(_) => Err(LocalConnectionError::Storage),
        }
    }

    fn save(&self, credential: &Credential) -> Result<(), LocalConnectionError> {
        let _guard = self.gate.lock().map_err(|_| LocalConnectionError::Storage)?;
        let bytes = Zeroizing::new(
            serde_json::to_vec(credential).map_err(|_| LocalConnectionError::Storage)?,
        );
        write_private_file(&self.path, &bytes).map_err(|_| LocalConnectionError::Storage)
    }

    fn delete(&self) -> Result<(), LocalConnectionError> {
        let _guard = self.gate.lock().map_err(|_| LocalConnectionError::Storage)?;
        match fs::remove_file(&self.path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(LocalConnectionError::Storage),
        }
    }
}

/// Private `0600` per-scope file-backed credential store for remote and T3
/// Connect grants on macOS. Scope keys are validated 64-char hex hashes.
pub struct RemoteCredentialsFileStore {
    dir: PathBuf,
    gate: Mutex<()>,
}

impl RemoteCredentialsFileStore {
    pub fn production() -> Result<Self, RemoteConnectionError> {
        let root = credentials_root().map_err(|_| RemoteConnectionError::Storage)?;
        Ok(Self::in_dir(root.join("scopes")))
    }

    pub fn in_dir(dir: PathBuf) -> Self {
        Self {
            dir,
            gate: Mutex::new(()),
        }
    }

    fn scope_path(&self, scope: &CredentialScope) -> Result<PathBuf, RemoteConnectionError> {
        let key = scope.key();
        if key.len() != 64 || !key.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(RemoteConnectionError::Storage);
        }
        Ok(self.dir.join(format!("{key}.bin")))
    }
}

impl RemoteCredentialStore for RemoteCredentialsFileStore {
    fn load(&self, scope: &CredentialScope) -> Result<Option<Zeroizing<Vec<u8>>>, RemoteConnectionError> {
        let _guard = self.gate.lock().map_err(|_| RemoteConnectionError::Storage)?;
        let path = self.scope_path(scope)?;
        match fs::read(&path) {
            Ok(bytes) => Ok(Some(Zeroizing::new(bytes))),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(_) => Err(RemoteConnectionError::Storage),
        }
    }

    fn save(&self, scope: &CredentialScope, secret: &[u8]) -> Result<(), RemoteConnectionError> {
        let _guard = self.gate.lock().map_err(|_| RemoteConnectionError::Storage)?;
        let path = self.scope_path(scope)?;
        write_private_file(&path, secret).map_err(|_| RemoteConnectionError::Storage)
    }

    fn delete(&self, scope: &CredentialScope) -> Result<(), RemoteConnectionError> {
        let _guard = self.gate.lock().map_err(|_| RemoteConnectionError::Storage)?;
        let path = self.scope_path(scope)?;
        match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(RemoteConnectionError::Storage),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bar_core::limits::CredentialStore as _;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn local_pairing_file_store_round_trips_with_private_permissions() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("creds").join("local-pairing.json");
        let store = LocalPairingFileStore::at_path(path.clone());
        assert!(store.load().unwrap().is_none());

        let credential = Credential::new(3773, "synthetic-token-value").unwrap();
        store.save(&credential).unwrap();

        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        let dir_mode = fs::metadata(path.parent().unwrap()).unwrap().permissions().mode() & 0o777;
        assert_eq!(dir_mode, 0o700);

        let loaded = store.load().unwrap().unwrap();
        assert_eq!(loaded.port, 3773);

        store.delete().unwrap();
        assert!(store.load().unwrap().is_none());
    }
}
