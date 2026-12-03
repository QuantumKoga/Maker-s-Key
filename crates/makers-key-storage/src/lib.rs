use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use makers_key_core::{OwnedVaultDto, PersistenceError, Vault, VaultId};
use uuid::Uuid;

static TEMP_FILE_COUNTER: AtomicU64 = AtomicU64::new(0);

const VAULT_FILE_EXTENSION: &str = "vault";

// -----------------------------------------------------------------------------
// Storage errors
// -----------------------------------------------------------------------------

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "storage I/O error: {error}"),
        }
    }
}

impl std::error::Error for StorageError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
        }
    }
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

// -----------------------------------------------------------------------------
// Codec errors
// -----------------------------------------------------------------------------

#[derive(Debug)]
pub enum CodecError {
    Json(serde_json::Error),
    Persistence(PersistenceError),
}

impl fmt::Display for CodecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(error) => write!(f, "JSON codec error: {error}"),
            Self::Persistence(error) => {
                write!(f, "vault persistence validation failed: {error}")
            }
        }
    }
}

impl std::error::Error for CodecError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(error) => Some(error),
            Self::Persistence(error) => Some(error),
        }
    }
}

impl From<serde_json::Error> for CodecError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

impl From<PersistenceError> for CodecError {
    fn from(error: PersistenceError) -> Self {
        Self::Persistence(error)
    }
}

// -----------------------------------------------------------------------------
// Repository errors
// -----------------------------------------------------------------------------

#[derive(Debug)]
pub enum RepositoryError {
    Storage(StorageError),
    Codec(CodecError),
    VaultIdMismatch { expected: VaultId, actual: VaultId },
}

impl fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Storage(error) => write!(f, "{error}"),
            Self::Codec(error) => write!(f, "{error}"),
            Self::VaultIdMismatch { expected, actual } => {
                write!(
                    f,
                    "vault ID mismatch: expected {}, got {}",
                    expected.as_uuid(),
                    actual.as_uuid()
                )
            }
        }
    }
}

impl std::error::Error for RepositoryError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Storage(error) => Some(error),
            Self::Codec(error) => Some(error),
            Self::VaultIdMismatch { .. } => None,
        }
    }
}

impl From<StorageError> for RepositoryError {
    fn from(error: StorageError) -> Self {
        Self::Storage(error)
    }
}

impl From<CodecError> for RepositoryError {
    fn from(error: CodecError) -> Self {
        Self::Codec(error)
    }
}

// -----------------------------------------------------------------------------
// Storage abstraction
// -----------------------------------------------------------------------------

/// Stores opaque vault payloads.
///
/// Storage implementations do not interpret payload contents.
/// Serialization and encryption belong to the codec layer.
pub trait VaultStorage {
    fn store(&self, id: VaultId, payload: &[u8]) -> Result<(), StorageError>;

    fn load(&self, id: VaultId) -> Result<Vec<u8>, StorageError>;

    fn delete(&self, id: VaultId) -> Result<(), StorageError>;

    fn list(&self) -> Result<Vec<VaultId>, StorageError>;
}

// -----------------------------------------------------------------------------
// Filesystem storage
// -----------------------------------------------------------------------------

/// Stores each vault payload in a separate file.
///
/// File contents are treated as opaque bytes. The backend does not know
/// whether they contain plaintext JSON or encrypted data.
pub struct FileSystemVaultStorage {
    directory: PathBuf,
}

impl FileSystemVaultStorage {
    pub fn new(directory: impl Into<PathBuf>) -> Result<Self, StorageError> {
        let directory = directory.into();
        fs::create_dir_all(&directory)?;

        Ok(Self { directory })
    }

    pub fn directory(&self) -> &Path {
        &self.directory
    }

    fn vault_path(&self, id: VaultId) -> PathBuf {
        self.directory
            .join(format!("{}.{VAULT_FILE_EXTENSION}", id.as_uuid()))
    }

    fn temporary_path(&self) -> PathBuf {
        let counter = TEMP_FILE_COUNTER.fetch_add(1, Ordering::Relaxed);

        self.directory
            .join(format!(".vault-{}-{counter}.tmp", std::process::id()))
    }

    fn write_atomically(&self, destination: &Path, payload: &[u8]) -> Result<(), StorageError> {
        let temporary = self.temporary_path();

        let result = (|| {
            let mut options = OpenOptions::new();
            options.write(true).create_new(true);

            // Restrict newly created vault files to the current user on Unix.
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }

            let mut file = options.open(&temporary)?;

            file.write_all(payload)?;
            file.sync_all()?;
            drop(file);

            // The temporary file is in the same directory, so rename is
            // atomic on supported local Unix filesystems.
            fs::rename(&temporary, destination)?;

            // Persist the directory entry update on Unix.
            #[cfg(unix)]
            {
                File::open(&self.directory)?.sync_all()?;
            }

            Ok::<(), io::Error>(())
        })();

        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }

        result.map_err(StorageError::Io)
    }
}

impl VaultStorage for FileSystemVaultStorage {
    fn store(&self, id: VaultId, payload: &[u8]) -> Result<(), StorageError> {
        self.write_atomically(&self.vault_path(id), payload)
    }

    fn load(&self, id: VaultId) -> Result<Vec<u8>, StorageError> {
        Ok(fs::read(self.vault_path(id))?)
    }

    fn delete(&self, id: VaultId) -> Result<(), StorageError> {
        let path = self.vault_path(id);

        match fs::remove_file(path) {
            Ok(()) => {
                #[cfg(unix)]
                File::open(&self.directory)?.sync_all()?;

                Ok(())
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(StorageError::Io(error)),
        }
    }

    fn list(&self) -> Result<Vec<VaultId>, StorageError> {
        let mut ids = Vec::new();

        for entry in fs::read_dir(&self.directory)? {
            let entry = entry?;
            let path = entry.path();

            if path.extension().and_then(|ext| ext.to_str()) != Some(VAULT_FILE_EXTENSION) {
                continue;
            }

            let Some(stem) = path.file_stem().and_then(|name| name.to_str()) else {
                continue;
            };

            if let Ok(uuid) = Uuid::parse_str(stem) {
                ids.push(VaultId::from_uuid(uuid));
            }
        }

        ids.sort_by_key(|id| id.as_uuid());

        Ok(ids)
    }
}

// -----------------------------------------------------------------------------
// Codec abstraction
// -----------------------------------------------------------------------------

/// Converts a domain vault to bytes and reconstructs it from bytes.
///
/// This abstraction allows replacing the plaintext JSON codec with an
/// encrypted codec without changing the storage backend.
pub trait VaultCodec {
    fn encode(&self, vault: &Vault) -> Result<Vec<u8>, CodecError>;

    fn decode(&self, payload: &[u8]) -> Result<Vault, CodecError>;
}

// -----------------------------------------------------------------------------
// Plaintext JSON codec
// -----------------------------------------------------------------------------

/// Development-only JSON codec.
///
/// WARNING: This codec serializes passwords in plaintext.
/// Do not use it to store real credentials.
pub struct PlaintextJsonVaultCodec;

impl VaultCodec for PlaintextJsonVaultCodec {
    fn encode(&self, vault: &Vault) -> Result<Vec<u8>, CodecError> {
        let dto = vault.to_dto();
        Ok(serde_json::to_vec(&dto)?)
    }

    fn decode(&self, payload: &[u8]) -> Result<Vault, CodecError> {
        let dto: OwnedVaultDto = serde_json::from_slice(payload)?;
        Ok(Vault::from_dto(dto)?)
    }
}

// -----------------------------------------------------------------------------
// Vault repository
// -----------------------------------------------------------------------------

/// Coordinates vault serialization and payload storage.
pub struct VaultRepository<S, C> {
    storage: S,
    codec: C,
}

impl<S, C> VaultRepository<S, C>
where
    S: VaultStorage,
    C: VaultCodec,
{
    pub fn new(storage: S, codec: C) -> Self {
        Self { storage, codec }
    }

    pub fn save(&self, vault: &Vault) -> Result<(), RepositoryError> {
        let payload = self.codec.encode(vault)?;
        self.storage.store(vault.id(), &payload)?;

        Ok(())
    }

    pub fn load(&self, id: VaultId) -> Result<Vault, RepositoryError> {
        let payload = self.storage.load(id)?;
        let vault = self.codec.decode(&payload)?;

        if vault.id() != id {
            return Err(RepositoryError::VaultIdMismatch {
                expected: id,
                actual: vault.id(),
            });
        }

        Ok(vault)
    }

    pub fn delete(&self, id: VaultId) -> Result<(), RepositoryError> {
        self.storage.delete(id)?;
        Ok(())
    }

    pub fn list(&self) -> Result<Vec<VaultId>, RepositoryError> {
        Ok(self.storage.list()?)
    }

    pub fn storage(&self) -> &S {
        &self.storage
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    use tempfile::tempdir;

    // -------------------------------------------------------------------------
    // Filesystem storage tests
    // -------------------------------------------------------------------------

    #[test]
    fn stores_and_loads_payload() {
        let directory = tempdir().unwrap();
        let storage = FileSystemVaultStorage::new(directory.path()).unwrap();
        let id = VaultId::new();
        let payload = b"example vault payload";

        storage.store(id, payload).unwrap();

        let loaded = storage.load(id).unwrap();

        assert_eq!(loaded, payload);
    }

    #[test]
    fn overwrites_existing_payload() {
        let directory = tempdir().unwrap();
        let storage = FileSystemVaultStorage::new(directory.path()).unwrap();
        let id = VaultId::new();

        storage.store(id, b"first payload").unwrap();
        storage.store(id, b"second payload").unwrap();

        let loaded = storage.load(id).unwrap();

        assert_eq!(loaded, b"second payload");
    }

    #[test]
    fn deletes_vault() {
        let directory = tempdir().unwrap();
        let storage = FileSystemVaultStorage::new(directory.path()).unwrap();
        let id = VaultId::new();

        storage.store(id, b"payload").unwrap();
        storage.delete(id).unwrap();

        assert!(!storage.vault_path(id).exists());
    }

    #[test]
    fn deleting_nonexistent_vault_is_successful() {
        let directory = tempdir().unwrap();
        let storage = FileSystemVaultStorage::new(directory.path()).unwrap();

        storage.delete(VaultId::new()).unwrap();
    }

    #[test]
    fn lists_vaults() {
        let directory = tempdir().unwrap();
        let storage = FileSystemVaultStorage::new(directory.path()).unwrap();

        let first_id = VaultId::new();
        let second_id = VaultId::new();

        storage.store(first_id, b"first").unwrap();
        storage.store(second_id, b"second").unwrap();

        let mut actual = storage.list().unwrap();
        actual.sort_by_key(|id| id.as_uuid());

        let mut expected = vec![first_id, second_id];
        expected.sort_by_key(|id| id.as_uuid());

        assert_eq!(actual, expected);
    }

    #[test]
    fn list_ignores_temporary_and_unrelated_files() {
        let directory = tempdir().unwrap();
        let storage = FileSystemVaultStorage::new(directory.path()).unwrap();

        let id = VaultId::new();
        storage.store(id, b"payload").unwrap();

        fs::write(directory.path().join("unrelated.txt"), b"not a vault").unwrap();

        fs::write(
            directory.path().join(".vault-leftover.tmp"),
            b"temporary data",
        )
        .unwrap();

        fs::write(
            directory.path().join("not-a-uuid.vault"),
            b"invalid vault filename",
        )
        .unwrap();

        assert_eq!(storage.list().unwrap(), vec![id]);
    }

    // -------------------------------------------------------------------------
    // Repository tests
    // -------------------------------------------------------------------------

    #[test]
    fn repository_roundtrip() {
        let directory = tempdir().unwrap();
        let storage = FileSystemVaultStorage::new(directory.path()).unwrap();

        let repository = VaultRepository::new(storage, PlaintextJsonVaultCodec);

        let vault = Vault::new("Test vault".to_owned()).unwrap();
        let id = vault.id();

        repository.save(&vault).unwrap();

        let loaded = repository.load(id).unwrap();

        assert_eq!(loaded.id(), vault.id());
        assert_eq!(loaded.name(), vault.name());
        assert_eq!(loaded.collections().count(), vault.collections().count());
        assert_eq!(loaded.entries().count(), vault.entries().count());
    }

    #[test]
    fn repository_lists_and_deletes_vaults() {
        let directory = tempdir().unwrap();
        let storage = FileSystemVaultStorage::new(directory.path()).unwrap();

        let repository = VaultRepository::new(storage, PlaintextJsonVaultCodec);

        let first = Vault::new("First".to_owned()).unwrap();
        let second = Vault::new("Second".to_owned()).unwrap();

        let first_id = first.id();
        let second_id = second.id();

        repository.save(&first).unwrap();
        repository.save(&second).unwrap();

        let mut ids = repository.list().unwrap();
        ids.sort_by_key(|id| id.as_uuid());

        let mut expected = vec![first_id, second_id];
        expected.sort_by_key(|id| id.as_uuid());

        assert_eq!(ids, expected);

        repository.delete(first_id).unwrap();

        assert_eq!(repository.list().unwrap(), vec![second_id]);
    }

    #[test]
    fn repository_rejects_vault_id_mismatch() {
        struct MockStorage;

        impl VaultStorage for MockStorage {
            fn store(&self, _id: VaultId, _payload: &[u8]) -> Result<(), StorageError> {
                Ok(())
            }

            fn load(&self, _id: VaultId) -> Result<Vec<u8>, StorageError> {
                Ok(Vec::new())
            }

            fn delete(&self, _id: VaultId) -> Result<(), StorageError> {
                Ok(())
            }

            fn list(&self) -> Result<Vec<VaultId>, StorageError> {
                Ok(Vec::new())
            }
        }

        struct FixedVaultCodec;

        impl VaultCodec for FixedVaultCodec {
            fn encode(&self, _vault: &Vault) -> Result<Vec<u8>, CodecError> {
                Ok(Vec::new())
            }

            fn decode(&self, _payload: &[u8]) -> Result<Vault, CodecError> {
                Vault::new("Different vault".to_owned())
                    .map_err(|error| CodecError::Persistence(PersistenceError::Validation(error)))
            }
        }

        let requested_id = VaultId::new();

        let repository = VaultRepository::new(MockStorage, FixedVaultCodec);

        let result = repository.load(requested_id);

        assert!(matches!(
            result,
            Err(RepositoryError::VaultIdMismatch { .. })
        ));
    }

    // -------------------------------------------------------------------------
    // Codec tests
    // -------------------------------------------------------------------------

    #[test]
    fn plaintext_json_codec_roundtrip() {
        let codec = PlaintextJsonVaultCodec;
        let vault = Vault::new("Codec test".to_owned()).unwrap();

        let encoded = codec.encode(&vault).unwrap();
        let decoded = codec.decode(&encoded).unwrap();

        assert_eq!(decoded.id(), vault.id());
        assert_eq!(decoded.name(), vault.name());
    }

    #[test]
    fn plaintext_json_codec_rejects_invalid_json() {
        let codec = PlaintextJsonVaultCodec;

        let result = codec.decode(b"this is not valid JSON");

        assert!(matches!(result, Err(CodecError::Json(_))));
    }
}
