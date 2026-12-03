use std::collections::{HashMap, HashSet};
use std::fmt;

use url::Url;
use uuid::Uuid;

// -----------------------------------------------------------------------------
// Identifiers
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VaultId(Uuid);

impl VaultId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn as_uuid(&self) -> Uuid {
        self.0
    }

    pub fn from_uuid(value: Uuid) -> Self {
        Self(value)
    }
}

impl Default for VaultId {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CollectionId(Uuid);

impl CollectionId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for CollectionId {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntryId(Uuid);

impl EntryId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for EntryId {
    fn default() -> Self {
        Self::new()
    }
}

// -----------------------------------------------------------------------------
// Errors
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    EmptyVaultName,
    EmptyCollectionName,
    EmptyEntryTitle,
    InvalidUrl,
    EmptyTag,
    DuplicateTag,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyVaultName => write!(f, "vault name cannot be empty"),
            Self::EmptyCollectionName => write!(f, "collection name cannot be empty"),
            Self::EmptyEntryTitle => write!(f, "entry title cannot be empty"),
            Self::InvalidUrl => write!(f, "URL must be an absolute URL with a host"),
            Self::EmptyTag => write!(f, "tag cannot be empty"),
            Self::DuplicateTag => write!(f, "tags cannot contain duplicates"),
        }
    }
}

impl std::error::Error for ValidationError {}

#[derive(Debug, PartialEq, Eq)]
pub enum VaultError {
    CollectionNotFound,
    ParentCollectionCannotHaveParent,
    CollectionNotEmpty,
    EntryNotFound,
    Validation(ValidationError),
}

impl From<ValidationError> for VaultError {
    fn from(error: ValidationError) -> Self {
        Self::Validation(error)
    }
}

impl fmt::Display for VaultError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CollectionNotFound => write!(f, "collection not found"),
            Self::ParentCollectionCannotHaveParent => {
                write!(f, "a nested collection cannot have children")
            }
            Self::CollectionNotEmpty => write!(f, "collection is not empty"),
            Self::EntryNotFound => write!(f, "entry not found"),
            Self::Validation(error) => write!(f, "validation failed: {error}"),
        }
    }
}

impl std::error::Error for VaultError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Validation(error) => Some(error),
            _ => None,
        }
    }
}

// -----------------------------------------------------------------------------
// Validation helpers
// -----------------------------------------------------------------------------

fn validate_non_empty(value: &str) -> bool {
    !value.trim().is_empty()
}

fn validate_url(value: &str) -> Result<(), ValidationError> {
    let parsed = Url::parse(value).map_err(|_| ValidationError::InvalidUrl)?;

    if parsed.host().is_none() {
        return Err(ValidationError::InvalidUrl);
    }

    Ok(())
}

fn normalize_tags(tags: Vec<String>) -> Result<Vec<String>, ValidationError> {
    let mut normalized = Vec::with_capacity(tags.len());
    let mut seen = HashSet::with_capacity(tags.len());

    for tag in tags {
        let tag = tag.trim().to_string();

        if tag.is_empty() {
            return Err(ValidationError::EmptyTag);
        }

        if !seen.insert(tag.clone()) {
            return Err(ValidationError::DuplicateTag);
        }

        normalized.push(tag);
    }

    Ok(normalized)
}

// -----------------------------------------------------------------------------
// Collection
// -----------------------------------------------------------------------------

#[derive(Debug)]
pub struct Collection {
    id: CollectionId,
    name: String,
    parent_id: Option<CollectionId>,
}

impl Collection {
    pub fn id(&self) -> CollectionId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn parent_id(&self) -> Option<CollectionId> {
        self.parent_id
    }
}

// -----------------------------------------------------------------------------
// Entry metadata
// -----------------------------------------------------------------------------

#[derive(Debug)]
pub struct EntryMetadata {
    id: EntryId,
    collection_id: CollectionId,
    title: String,
    description: Option<String>,
    tags: Vec<String>,
}

impl EntryMetadata {
    pub fn id(&self) -> EntryId {
        self.id
    }

    pub fn collection_id(&self) -> CollectionId {
        self.collection_id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    pub fn tags(&self) -> &[String] {
        &self.tags
    }
}

// -----------------------------------------------------------------------------
// Password entry
// -----------------------------------------------------------------------------

pub struct PasswordEntry {
    username: String,
    password: String,
    url: Option<String>,
    notes: Option<String>,
}

impl PasswordEntry {
    pub fn new(
        username: String,
        password: String,
        url: Option<String>,
        notes: Option<String>,
    ) -> Result<Self, ValidationError> {
        if let Some(url) = url.as_deref() {
            validate_url(url)?;
        }

        Ok(Self {
            username,
            password,
            url,
            notes,
        })
    }

    pub fn username(&self) -> &str {
        &self.username
    }

    pub fn password(&self) -> &str {
        &self.password
    }

    pub fn url(&self) -> Option<&str> {
        self.url.as_deref()
    }

    pub fn notes(&self) -> Option<&str> {
        self.notes.as_deref()
    }
}

impl fmt::Debug for PasswordEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PasswordEntry")
            .field("username", &self.username)
            .field("password", &"[REDACTED]")
            .field("url", &self.url)
            .field("notes", &self.notes)
            .finish()
    }
}

// -----------------------------------------------------------------------------
// Entry content
// -----------------------------------------------------------------------------

#[derive(Debug)]
pub enum EntryContent {
    Password(PasswordEntry),
}

// -----------------------------------------------------------------------------
// Entry
// -----------------------------------------------------------------------------

pub struct Entry {
    metadata: EntryMetadata,
    content: EntryContent,
}

impl Entry {
    pub fn metadata(&self) -> &EntryMetadata {
        &self.metadata
    }

    pub fn content(&self) -> &EntryContent {
        &self.content
    }
}

// -----------------------------------------------------------------------------
// Vault
// -----------------------------------------------------------------------------

pub struct Vault {
    id: VaultId,
    name: String,
    collections: HashMap<CollectionId, Collection>,
    entries: HashMap<EntryId, Entry>,
}

impl Vault {
    pub fn new(name: String) -> Result<Self, ValidationError> {
        if !validate_non_empty(&name) {
            return Err(ValidationError::EmptyVaultName);
        }

        Ok(Self {
            id: VaultId::new(),
            name,
            collections: HashMap::new(),
            entries: HashMap::new(),
        })
    }

    pub fn id(&self) -> VaultId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn collections(&self) -> impl Iterator<Item = &Collection> {
        self.collections.values()
    }

    pub fn entries(&self) -> impl Iterator<Item = &Entry> {
        self.entries.values()
    }

    // -------------------------------------------------------------------------
    // Collection operations
    // -------------------------------------------------------------------------

    pub fn add_collection(
        &mut self,
        name: String,
        parent_id: Option<CollectionId>,
    ) -> Result<CollectionId, VaultError> {
        if !validate_non_empty(&name) {
            return Err(ValidationError::EmptyCollectionName.into());
        }

        if let Some(parent_id) = parent_id {
            let parent = self
                .collections
                .get(&parent_id)
                .ok_or(VaultError::CollectionNotFound)?;

            if parent.parent_id.is_some() {
                return Err(VaultError::ParentCollectionCannotHaveParent);
            }
        }

        let id = CollectionId::new();

        let collection = Collection {
            id,
            name,
            parent_id,
        };

        self.collections.insert(id, collection);

        Ok(id)
    }

    pub fn rename_collection(
        &mut self,
        collection_id: CollectionId,
        new_name: String,
    ) -> Result<(), VaultError> {
        let collection = self
            .collections
            .get_mut(&collection_id)
            .ok_or(VaultError::CollectionNotFound)?;

        if !validate_non_empty(&new_name) {
            return Err(ValidationError::EmptyCollectionName.into());
        }

        collection.name = new_name;

        Ok(())
    }

    pub fn remove_collection(&mut self, collection_id: CollectionId) -> Result<(), VaultError> {
        if !self.collections.contains_key(&collection_id) {
            return Err(VaultError::CollectionNotFound);
        }

        let has_children = self
            .collections
            .values()
            .any(|collection| collection.parent_id == Some(collection_id));

        let has_entries = self
            .entries
            .values()
            .any(|entry| entry.metadata.collection_id == collection_id);

        if has_children || has_entries {
            return Err(VaultError::CollectionNotEmpty);
        }

        self.collections.remove(&collection_id);

        Ok(())
    }

    // -------------------------------------------------------------------------
    // Entry operations
    // -------------------------------------------------------------------------

    pub fn add_password_entry(
        &mut self,
        collection_id: CollectionId,
        title: String,
        username: String,
        password: String,
        url: Option<String>,
        notes: Option<String>,
    ) -> Result<EntryId, VaultError> {
        if !self.collections.contains_key(&collection_id) {
            return Err(VaultError::CollectionNotFound);
        }

        if !validate_non_empty(&title) {
            return Err(ValidationError::EmptyEntryTitle.into());
        }

        let password_entry = PasswordEntry::new(username, password, url, notes)?;

        let id = EntryId::new();

        let metadata = EntryMetadata {
            id,
            collection_id,
            title,
            description: None,
            tags: Vec::new(),
        };

        let content = EntryContent::Password(password_entry);
        let entry = Entry { metadata, content };

        self.entries.insert(id, entry);

        Ok(id)
    }

    pub fn rename_entry(&mut self, entry_id: EntryId, new_title: String) -> Result<(), VaultError> {
        let entry = self
            .entries
            .get_mut(&entry_id)
            .ok_or(VaultError::EntryNotFound)?;

        if !validate_non_empty(&new_title) {
            return Err(ValidationError::EmptyEntryTitle.into());
        }

        entry.metadata.title = new_title;

        Ok(())
    }

    pub fn update_entry_metadata(
        &mut self,
        entry_id: EntryId,
        title: String,
        description: Option<String>,
        tags: Vec<String>,
    ) -> Result<(), VaultError> {
        // Check the entry before doing any validation or mutation.
        if !self.entries.contains_key(&entry_id) {
            return Err(VaultError::EntryNotFound);
        }

        // Validate every field before changing the entry.
        if !validate_non_empty(&title) {
            return Err(ValidationError::EmptyEntryTitle.into());
        }

        let tags = normalize_tags(tags)?;

        // All validation succeeded. We can now safely mutate the entry.
        let entry = self
            .entries
            .get_mut(&entry_id)
            .ok_or(VaultError::EntryNotFound)?;

        entry.metadata.title = title;
        entry.metadata.description = description;
        entry.metadata.tags = tags;

        Ok(())
    }

    pub fn move_entry(
        &mut self,
        entry_id: EntryId,
        target_collection_id: CollectionId,
    ) -> Result<(), VaultError> {
        if !self.entries.contains_key(&entry_id) {
            return Err(VaultError::EntryNotFound);
        }

        if !self.collections.contains_key(&target_collection_id) {
            return Err(VaultError::CollectionNotFound);
        }

        let entry = self
            .entries
            .get_mut(&entry_id)
            .ok_or(VaultError::EntryNotFound)?;

        entry.metadata.collection_id = target_collection_id;

        Ok(())
    }

    pub fn update_password_entry(
        &mut self,
        entry_id: EntryId,
        new_content: PasswordEntry,
    ) -> Result<(), VaultError> {
        let entry = self
            .entries
            .get_mut(&entry_id)
            .ok_or(VaultError::EntryNotFound)?;

        entry.content = EntryContent::Password(new_content);

        Ok(())
    }

    pub fn remove_entry(&mut self, entry_id: EntryId) -> Result<(), VaultError> {
        self.entries
            .remove(&entry_id)
            .map(|_| ())
            .ok_or(VaultError::EntryNotFound)
    }
}

// -----------------------------------------------------------------------------
// Persistence DTOs
// -----------------------------------------------------------------------------

/// The current version of the serialized vault schema.
pub const VAULT_SCHEMA_VERSION: u32 = 1;

/// Errors that can occur while reconstructing a domain vault from persisted data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PersistenceError {
    UnsupportedSchemaVersion(u32),
    DuplicateCollectionId,
    DuplicateEntryId,
    MissingParentCollection,
    InvalidCollectionHierarchy,
    MissingEntryCollection,
    Validation(ValidationError),
}

impl fmt::Display for PersistenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedSchemaVersion(version) => {
                write!(f, "unsupported vault schema version: {version}")
            }
            Self::DuplicateCollectionId => write!(f, "duplicate collection ID in vault data"),
            Self::DuplicateEntryId => write!(f, "duplicate entry ID in vault data"),
            Self::MissingParentCollection => {
                write!(f, "collection references a parent that does not exist")
            }
            Self::InvalidCollectionHierarchy => {
                write!(
                    f,
                    "collection hierarchy is invalid or exceeds the supported depth"
                )
            }
            Self::MissingEntryCollection => {
                write!(f, "entry references a collection that does not exist")
            }
            Self::Validation(error) => write!(f, "vault data validation failed: {error}"),
        }
    }
}

impl std::error::Error for PersistenceError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Validation(error) => Some(error),
            _ => None,
        }
    }
}

impl From<ValidationError> for PersistenceError {
    fn from(error: ValidationError) -> Self {
        Self::Validation(error)
    }
}

/// A borrowed, serialization-only representation of a vault.
///
/// It borrows strings (including passwords) from the domain model, avoiding
/// additional secret copies when serializing the vault.
#[derive(serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct VaultDto<'a> {
    schema_version: u32,
    id: Uuid,
    name: &'a str,
    collections: Vec<CollectionDto<'a>>,
    entries: Vec<EntryDto<'a>>,
}

#[derive(serde::Serialize)]
#[serde(deny_unknown_fields)]
struct CollectionDto<'a> {
    id: Uuid,
    name: &'a str,
    parent_id: Option<Uuid>,
}

#[derive(serde::Serialize)]
#[serde(deny_unknown_fields)]
struct EntryDto<'a> {
    id: Uuid,
    collection_id: Uuid,
    title: &'a str,
    description: Option<&'a str>,
    tags: Vec<&'a str>,
    content: EntryContentDto<'a>,
}

#[derive(serde::Serialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
enum EntryContentDto<'a> {
    Password(PasswordEntryDto<'a>),
}

#[derive(serde::Serialize)]
#[serde(deny_unknown_fields)]
struct PasswordEntryDto<'a> {
    username: &'a str,
    password: &'a str,
    url: Option<&'a str>,
    notes: Option<&'a str>,
}

/// An owned DTO used when reading persisted vault data.
///
/// This type intentionally does not implement `Debug`, because it contains
/// credentials in plaintext after deserialization.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OwnedVaultDto {
    schema_version: u32,
    id: Uuid,
    name: String,
    collections: Vec<OwnedCollectionDto>,
    entries: Vec<OwnedEntryDto>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct OwnedCollectionDto {
    id: Uuid,
    name: String,
    parent_id: Option<Uuid>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct OwnedEntryDto {
    id: Uuid,
    collection_id: Uuid,
    title: String,
    description: Option<String>,
    tags: Vec<String>,
    content: OwnedEntryContentDto,
}

#[derive(serde::Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
enum OwnedEntryContentDto {
    Password(OwnedPasswordEntryDto),
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct OwnedPasswordEntryDto {
    username: String,
    password: String,
    url: Option<String>,
    notes: Option<String>,
}

impl Vault {
    /// Creates a borrowed DTO that can be serialized with Serde.
    ///
    /// Collections and entries are sorted by ID so the resulting JSON is
    /// deterministic despite the domain model using hash maps.
    pub fn to_dto(&self) -> VaultDto<'_> {
        let mut collections: Vec<&Collection> = self.collections.values().collect();
        collections.sort_by_key(|collection| collection.id.0);

        let mut entries: Vec<&Entry> = self.entries.values().collect();
        entries.sort_by_key(|entry| entry.metadata.id.0);

        let collection_dtos = collections
            .into_iter()
            .map(|collection| CollectionDto {
                id: collection.id.0,
                name: &collection.name,
                parent_id: collection.parent_id.map(|id| id.0),
            })
            .collect();

        let entry_dtos = entries
            .into_iter()
            .map(|entry| {
                let content = match &entry.content {
                    EntryContent::Password(password) => {
                        EntryContentDto::Password(PasswordEntryDto {
                            username: &password.username,
                            password: &password.password,
                            url: password.url.as_deref(),
                            notes: password.notes.as_deref(),
                        })
                    }
                };

                EntryDto {
                    id: entry.metadata.id.0,
                    collection_id: entry.metadata.collection_id.0,
                    title: &entry.metadata.title,
                    description: entry.metadata.description.as_deref(),
                    tags: entry.metadata.tags.iter().map(String::as_str).collect(),
                    content,
                }
            })
            .collect();

        VaultDto {
            schema_version: VAULT_SCHEMA_VERSION,
            id: self.id.0,
            name: &self.name,
            collections: collection_dtos,
            entries: entry_dtos,
        }
    }

    /// Reconstructs a domain vault from an owned DTO, validating all domain
    /// invariants before returning it to the caller.
    pub fn from_dto(dto: OwnedVaultDto) -> Result<Self, PersistenceError> {
        if dto.schema_version != VAULT_SCHEMA_VERSION {
            return Err(PersistenceError::UnsupportedSchemaVersion(
                dto.schema_version,
            ));
        }

        if !validate_non_empty(&dto.name) {
            return Err(ValidationError::EmptyVaultName.into());
        }

        let mut collections = HashMap::with_capacity(dto.collections.len());

        for collection_dto in dto.collections {
            if !validate_non_empty(&collection_dto.name) {
                return Err(ValidationError::EmptyCollectionName.into());
            }

            let id = CollectionId(collection_dto.id);
            let collection = Collection {
                id,
                name: collection_dto.name,
                parent_id: collection_dto.parent_id.map(CollectionId),
            };

            if collections.insert(id, collection).is_some() {
                return Err(PersistenceError::DuplicateCollectionId);
            }
        }

        // First pass: verify that every referenced parent exists.
        // This must happen before hierarchy validation because HashMap
        // iteration order is not deterministic.
        for collection in collections.values() {
            if let Some(parent_id) = collection.parent_id
                && !collections.contains_key(&parent_id)
            {
                return Err(PersistenceError::MissingParentCollection);
            }
        }

        // Second pass: validate hierarchy depth.
        // A parent that itself has a parent would create a third level.
        // This also rejects self-parenting and cyclic hierarchies.
        for collection in collections.values() {
            if let Some(parent_id) = collection.parent_id {
                let parent = collections
                    .get(&parent_id)
                    .ok_or(PersistenceError::MissingParentCollection)?;

                if parent.parent_id.is_some() {
                    return Err(PersistenceError::InvalidCollectionHierarchy);
                }
            }
        }

        let mut entries = HashMap::with_capacity(dto.entries.len());

        for entry_dto in dto.entries {
            if !collections.contains_key(&CollectionId(entry_dto.collection_id)) {
                return Err(PersistenceError::MissingEntryCollection);
            }

            if !validate_non_empty(&entry_dto.title) {
                return Err(ValidationError::EmptyEntryTitle.into());
            }

            let tags = normalize_tags(entry_dto.tags)?;
            let content = match entry_dto.content {
                OwnedEntryContentDto::Password(password) => {
                    EntryContent::Password(PasswordEntry::new(
                        password.username,
                        password.password,
                        password.url,
                        password.notes,
                    )?)
                }
            };

            let id = EntryId(entry_dto.id);
            let entry = Entry {
                metadata: EntryMetadata {
                    id,
                    collection_id: CollectionId(entry_dto.collection_id),
                    title: entry_dto.title,
                    description: entry_dto.description,
                    tags,
                },
                content,
            };

            if entries.insert(id, entry).is_some() {
                return Err(PersistenceError::DuplicateEntryId);
            }
        }

        Ok(Self {
            id: VaultId(dto.id),
            name: dto.name,
            collections,
            entries,
        })
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn create_vault() -> Vault {
        Vault::new("Test Vault".to_string()).unwrap()
    }

    fn create_password_entry(vault: &mut Vault, collection_id: CollectionId) -> EntryId {
        vault
            .add_password_entry(
                collection_id,
                "GitHub".to_string(),
                "user@example.com".to_string(),
                "secret123".to_string(),
                Some("https://github.com".to_string()),
                None,
            )
            .unwrap()
    }

    #[test]
    fn creates_vault() {
        let vault = create_vault();

        assert_eq!(vault.name(), "Test Vault");
        assert_eq!(vault.collections().count(), 0);
        assert_eq!(vault.entries().count(), 0);
    }

    #[test]
    fn rejects_empty_vault_name() {
        assert_eq!(
            Vault::new("   ".to_string()).err(),
            Some(ValidationError::EmptyVaultName)
        );
    }

    #[test]
    fn creates_root_collection() {
        let mut vault = create_vault();

        let collection_id = vault.add_collection("Personal".to_string(), None).unwrap();
        let collection = vault.collections().next().unwrap();

        assert_eq!(collection.id(), collection_id);
        assert_eq!(collection.name(), "Personal");
        assert_eq!(collection.parent_id(), None);
    }

    #[test]
    fn creates_nested_collection() {
        let mut vault = create_vault();

        let parent_id = vault.add_collection("Personal".to_string(), None).unwrap();
        let child_id = vault
            .add_collection("Social Media".to_string(), Some(parent_id))
            .unwrap();

        let child = vault
            .collections()
            .find(|collection| collection.id() == child_id)
            .unwrap();

        assert_eq!(child.parent_id(), Some(parent_id));
    }

    #[test]
    fn rejects_empty_collection_name() {
        let mut vault = create_vault();

        assert_eq!(
            vault.add_collection("  ".to_string(), None),
            Err(VaultError::Validation(ValidationError::EmptyCollectionName))
        );
    }

    #[test]
    fn rejects_third_collection_level() {
        let mut vault = create_vault();

        let root_id = vault.add_collection("Root".to_string(), None).unwrap();
        let child_id = vault
            .add_collection("Child".to_string(), Some(root_id))
            .unwrap();

        let result = vault.add_collection("Grandchild".to_string(), Some(child_id));

        assert_eq!(result, Err(VaultError::ParentCollectionCannotHaveParent));
    }

    #[test]
    fn rejects_entry_without_existing_collection() {
        let mut vault = create_vault();

        let result = vault.add_password_entry(
            CollectionId::new(),
            "GitHub".to_string(),
            "user@example.com".to_string(),
            "secret123".to_string(),
            None,
            None,
        );

        assert_eq!(result, Err(VaultError::CollectionNotFound));
    }

    #[test]
    fn rejects_empty_entry_title() {
        let mut vault = create_vault();
        let collection_id = vault.add_collection("Personal".to_string(), None).unwrap();

        let result = vault.add_password_entry(
            collection_id,
            "   ".to_string(),
            "user".to_string(),
            "password".to_string(),
            None,
            None,
        );

        assert_eq!(
            result,
            Err(VaultError::Validation(ValidationError::EmptyEntryTitle))
        );
        assert_eq!(vault.entries().count(), 0);
    }

    #[test]
    fn rejects_invalid_url() {
        let result = PasswordEntry::new(
            "user".to_string(),
            "password".to_string(),
            Some("not a url".to_string()),
            None,
        );

        assert_eq!(result.err(), Some(ValidationError::InvalidUrl));
    }

    #[test]
    fn accepts_empty_username_and_password() {
        let result = PasswordEntry::new(String::new(), String::new(), None, None);

        assert!(result.is_ok());
    }

    #[test]
    fn password_is_not_exposed_in_debug_output() {
        let password_entry = PasswordEntry::new(
            "user".to_string(),
            "super-secret-password".to_string(),
            None,
            None,
        )
        .unwrap();

        let debug_output = format!("{password_entry:?}");

        assert!(!debug_output.contains("super-secret-password"));
        assert!(debug_output.contains("[REDACTED]"));
    }

    #[test]
    fn removes_entry_from_current_state() {
        let mut vault = create_vault();
        let collection_id = vault.add_collection("Personal".to_string(), None).unwrap();
        let entry_id = create_password_entry(&mut vault, collection_id);

        assert_eq!(vault.entries().count(), 1);

        vault.remove_entry(entry_id).unwrap();

        assert_eq!(vault.entries().count(), 0);
        assert_eq!(vault.remove_entry(entry_id), Err(VaultError::EntryNotFound));
    }

    #[test]
    fn renames_collection() {
        let mut vault = create_vault();
        let collection_id = vault.add_collection("Old name".to_string(), None).unwrap();

        vault
            .rename_collection(collection_id, "New name".to_string())
            .unwrap();

        let collection = vault.collections().next().unwrap();

        assert_eq!(collection.name(), "New name");
    }

    #[test]
    fn rejects_renaming_collection_to_empty_name() {
        let mut vault = create_vault();
        let collection_id = vault.add_collection("Personal".to_string(), None).unwrap();

        let result = vault.rename_collection(collection_id, " ".to_string());

        assert_eq!(
            result,
            Err(VaultError::Validation(ValidationError::EmptyCollectionName))
        );

        let collection = vault.collections().next().unwrap();
        assert_eq!(collection.name(), "Personal");
    }

    #[test]
    fn rejects_renaming_nonexistent_collection() {
        let mut vault = create_vault();

        let result = vault.rename_collection(CollectionId::new(), "New name".to_string());

        assert_eq!(result, Err(VaultError::CollectionNotFound));
    }

    #[test]
    fn removes_empty_collection() {
        let mut vault = create_vault();
        let collection_id = vault.add_collection("Temporary".to_string(), None).unwrap();

        assert_eq!(vault.collections().count(), 1);

        vault.remove_collection(collection_id).unwrap();

        assert_eq!(vault.collections().count(), 0);
    }

    #[test]
    fn rejects_removing_collection_with_entries() {
        let mut vault = create_vault();
        let collection_id = vault.add_collection("Personal".to_string(), None).unwrap();

        create_password_entry(&mut vault, collection_id);

        let result = vault.remove_collection(collection_id);

        assert_eq!(result, Err(VaultError::CollectionNotEmpty));
        assert_eq!(vault.collections().count(), 1);
        assert_eq!(vault.entries().count(), 1);
    }

    #[test]
    fn rejects_removing_collection_with_children() {
        let mut vault = create_vault();
        let parent_id = vault.add_collection("Parent".to_string(), None).unwrap();

        vault
            .add_collection("Child".to_string(), Some(parent_id))
            .unwrap();

        let result = vault.remove_collection(parent_id);

        assert_eq!(result, Err(VaultError::CollectionNotEmpty));
        assert_eq!(vault.collections().count(), 2);
    }

    #[test]
    fn renames_entry() {
        let mut vault = create_vault();
        let collection_id = vault.add_collection("Personal".to_string(), None).unwrap();
        let entry_id = create_password_entry(&mut vault, collection_id);

        vault
            .rename_entry(entry_id, "New title".to_string())
            .unwrap();

        let entry = vault.entries().next().unwrap();

        assert_eq!(entry.metadata().title(), "New title");
    }

    #[test]
    fn rejects_renaming_entry_to_empty_title() {
        let mut vault = create_vault();
        let collection_id = vault.add_collection("Personal".to_string(), None).unwrap();
        let entry_id = create_password_entry(&mut vault, collection_id);

        let result = vault.rename_entry(entry_id, "  ".to_string());

        assert_eq!(
            result,
            Err(VaultError::Validation(ValidationError::EmptyEntryTitle))
        );

        let entry = vault.entries().next().unwrap();
        assert_eq!(entry.metadata().title(), "GitHub");
    }

    #[test]
    fn updates_entry_metadata() {
        let mut vault = create_vault();
        let collection_id = vault.add_collection("Personal".to_string(), None).unwrap();
        let entry_id = create_password_entry(&mut vault, collection_id);

        vault
            .update_entry_metadata(
                entry_id,
                "GitHub account".to_string(),
                Some("Personal development account".to_string()),
                vec!["development".to_string(), "work".to_string()],
            )
            .unwrap();

        let entry = vault.entries().next().unwrap();
        let metadata = entry.metadata();

        assert_eq!(metadata.title(), "GitHub account");
        assert_eq!(metadata.description(), Some("Personal development account"));
        assert_eq!(
            metadata.tags(),
            &["development".to_string(), "work".to_string()]
        );
    }

    #[test]
    fn trims_whitespace_from_tags() {
        let mut vault = create_vault();
        let collection_id = vault.add_collection("Personal".to_string(), None).unwrap();
        let entry_id = create_password_entry(&mut vault, collection_id);

        vault
            .update_entry_metadata(
                entry_id,
                "GitHub".to_string(),
                None,
                vec!["  development  ".to_string(), " work ".to_string()],
            )
            .unwrap();

        let entry = vault.entries().next().unwrap();

        assert_eq!(
            entry.metadata().tags(),
            &["development".to_string(), "work".to_string()]
        );
    }

    #[test]
    fn rejects_empty_tag() {
        let mut vault = create_vault();
        let collection_id = vault.add_collection("Personal".to_string(), None).unwrap();
        let entry_id = create_password_entry(&mut vault, collection_id);

        let result = vault.update_entry_metadata(
            entry_id,
            "GitHub".to_string(),
            None,
            vec!["development".to_string(), "   ".to_string()],
        );

        assert_eq!(
            result,
            Err(VaultError::Validation(ValidationError::EmptyTag))
        );
    }

    #[test]
    fn rejects_duplicate_tags() {
        let mut vault = create_vault();
        let collection_id = vault.add_collection("Personal".to_string(), None).unwrap();
        let entry_id = create_password_entry(&mut vault, collection_id);

        let result = vault.update_entry_metadata(
            entry_id,
            "GitHub".to_string(),
            None,
            vec!["Rust".to_string(), " Rust ".to_string()],
        );

        assert_eq!(
            result,
            Err(VaultError::Validation(ValidationError::DuplicateTag))
        );
    }

    #[test]
    fn failed_metadata_update_does_not_modify_entry() {
        let mut vault = create_vault();
        let collection_id = vault.add_collection("Personal".to_string(), None).unwrap();
        let entry_id = create_password_entry(&mut vault, collection_id);

        vault
            .update_entry_metadata(
                entry_id,
                "Original title".to_string(),
                Some("Original description".to_string()),
                vec!["original".to_string()],
            )
            .unwrap();

        let result = vault.update_entry_metadata(
            entry_id,
            "New title".to_string(),
            Some("New description".to_string()),
            vec!["duplicate".to_string(), " duplicate ".to_string()],
        );

        assert_eq!(
            result,
            Err(VaultError::Validation(ValidationError::DuplicateTag))
        );

        let entry = vault.entries().next().unwrap();
        let metadata = entry.metadata();

        assert_eq!(metadata.title(), "Original title");
        assert_eq!(metadata.description(), Some("Original description"));
        assert_eq!(metadata.tags(), &["original".to_string()]);
    }

    #[test]
    fn rejects_updating_metadata_of_nonexistent_entry() {
        let mut vault = create_vault();

        let result = vault.update_entry_metadata(EntryId::new(), "Title".to_string(), None, vec![]);

        assert_eq!(result, Err(VaultError::EntryNotFound));
    }

    #[test]
    fn moves_entry_without_changing_its_id() {
        let mut vault = create_vault();

        let first_collection = vault.add_collection("Personal".to_string(), None).unwrap();
        let second_collection = vault.add_collection("Work".to_string(), None).unwrap();

        let entry_id = create_password_entry(&mut vault, first_collection);

        vault.move_entry(entry_id, second_collection).unwrap();

        let entry = vault
            .entries()
            .find(|entry| entry.metadata().id() == entry_id)
            .unwrap();

        assert_eq!(entry.metadata().id(), entry_id);
        assert_eq!(entry.metadata().collection_id(), second_collection);
        assert_eq!(vault.entries().count(), 1);
    }

    #[test]
    fn rejects_moving_entry_to_nonexistent_collection() {
        let mut vault = create_vault();
        let collection_id = vault.add_collection("Personal".to_string(), None).unwrap();
        let entry_id = create_password_entry(&mut vault, collection_id);

        let result = vault.move_entry(entry_id, CollectionId::new());

        assert_eq!(result, Err(VaultError::CollectionNotFound));

        let entry = vault.entries().next().unwrap();
        assert_eq!(entry.metadata().collection_id(), collection_id);
    }

    #[test]
    fn updates_password_entry() {
        let mut vault = create_vault();
        let collection_id = vault.add_collection("Personal".to_string(), None).unwrap();
        let entry_id = create_password_entry(&mut vault, collection_id);

        let new_content = PasswordEntry::new(
            "new-user@example.com".to_string(),
            "new-secret".to_string(),
            Some("https://example.com".to_string()),
            Some("Updated credentials".to_string()),
        )
        .unwrap();

        vault.update_password_entry(entry_id, new_content).unwrap();

        let entry = vault.entries().next().unwrap();

        match entry.content() {
            EntryContent::Password(password) => {
                assert_eq!(password.username(), "new-user@example.com");
                assert_eq!(password.password(), "new-secret");
                assert_eq!(password.url(), Some("https://example.com"));
                assert_eq!(password.notes(), Some("Updated credentials"));
            }
        }
    }

    #[test]
    fn rejects_updating_nonexistent_entry() {
        let mut vault = create_vault();

        let new_content =
            PasswordEntry::new("user".to_string(), "password".to_string(), None, None).unwrap();

        let result = vault.update_password_entry(EntryId::new(), new_content);

        assert_eq!(result, Err(VaultError::EntryNotFound));
    }

    #[test]
    fn serializes_and_deserializes_vault_without_changing_its_data() {
        let mut vault = create_vault();
        let collection_id = vault.add_collection("Personal".to_string(), None).unwrap();
        let entry_id = create_password_entry(&mut vault, collection_id);
        vault
            .update_entry_metadata(
                entry_id,
                "GitHub".to_string(),
                Some("Development account".to_string()),
                vec!["code".to_string(), "personal".to_string()],
            )
            .unwrap();

        let json = serde_json::to_string(&vault.to_dto()).unwrap();
        let dto: OwnedVaultDto = serde_json::from_str(&json).unwrap();
        let restored = Vault::from_dto(dto).unwrap();

        assert_eq!(restored.id(), vault.id());
        assert_eq!(restored.name(), vault.name());
        assert_eq!(restored.collections().count(), 1);
        assert_eq!(restored.entries().count(), 1);

        let restored_entry = restored.entries().next().unwrap();
        assert_eq!(restored_entry.metadata().id(), entry_id);
        assert_eq!(restored_entry.metadata().title(), "GitHub");
        assert_eq!(
            restored_entry.metadata().description(),
            Some("Development account")
        );
        assert_eq!(
            restored_entry.metadata().tags(),
            &["code".to_string(), "personal".to_string()]
        );

        match restored_entry.content() {
            EntryContent::Password(password) => {
                assert_eq!(password.username(), "user@example.com");
                assert_eq!(password.password(), "secret123");
                assert_eq!(password.url(), Some("https://github.com"));
            }
        }
    }

    #[test]
    fn serialized_vault_has_a_schema_version() {
        let vault = create_vault();
        let value = serde_json::to_value(vault.to_dto()).unwrap();

        assert_eq!(value["schema_version"], VAULT_SCHEMA_VERSION);
    }

    #[test]
    fn rejects_unsupported_schema_version() {
        let vault = create_vault();
        let mut value = serde_json::to_value(vault.to_dto()).unwrap();
        value["schema_version"] = serde_json::json!(999);
        let dto: OwnedVaultDto = serde_json::from_value(value).unwrap();

        assert_eq!(
            Vault::from_dto(dto).err(),
            Some(PersistenceError::UnsupportedSchemaVersion(999))
        );
    }

    #[test]
    fn rejects_duplicate_collection_ids_in_persisted_data() {
        let mut vault = create_vault();
        vault.add_collection("Personal".to_string(), None).unwrap();
        let mut value = serde_json::to_value(vault.to_dto()).unwrap();
        let first = value["collections"][0].clone();
        value["collections"].as_array_mut().unwrap().push(first);
        let dto: OwnedVaultDto = serde_json::from_value(value).unwrap();

        assert_eq!(
            Vault::from_dto(dto).err(),
            Some(PersistenceError::DuplicateCollectionId)
        );
    }

    #[test]
    fn rejects_missing_parent_collection_in_persisted_data() {
        let mut vault = create_vault();
        // The public API correctly prevents invalid references, so construct
        // a valid DTO and then alter its parent reference as an untrusted file could.
        let root_id = vault.add_collection("Root".to_string(), None).unwrap();
        let child_id = vault
            .add_collection("Child".to_string(), Some(root_id))
            .unwrap();
        let _ = child_id;
        let mut value = serde_json::to_value(vault.to_dto()).unwrap();
        value["collections"][0]["parent_id"] = serde_json::json!(Uuid::new_v4());
        let dto: OwnedVaultDto = serde_json::from_value(value).unwrap();

        assert_eq!(
            Vault::from_dto(dto).err(),
            Some(PersistenceError::MissingParentCollection)
        );
    }

    #[test]
    fn rejects_collection_hierarchy_deeper_than_two_levels() {
        let mut vault = create_vault();
        let root_id = vault.add_collection("Root".to_string(), None).unwrap();
        vault
            .add_collection("Child".to_string(), Some(root_id))
            .unwrap();
        let mut value = serde_json::to_value(vault.to_dto()).unwrap();
        let child_id = value["collections"]
            .as_array()
            .unwrap()
            .iter()
            .find(|collection| !collection["parent_id"].is_null())
            .unwrap()["id"]
            .clone();
        value["collections"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({
                "id": Uuid::new_v4(),
                "name": "Grandchild",
                "parent_id": child_id,
            }));
        let dto: OwnedVaultDto = serde_json::from_value(value).unwrap();

        assert_eq!(
            Vault::from_dto(dto).err(),
            Some(PersistenceError::InvalidCollectionHierarchy)
        );
    }

    #[test]
    fn rejects_invalid_url_in_persisted_password_entry() {
        let mut vault = create_vault();
        let collection_id = vault.add_collection("Personal".to_string(), None).unwrap();
        create_password_entry(&mut vault, collection_id);
        let mut value = serde_json::to_value(vault.to_dto()).unwrap();
        value["entries"][0]["content"]["data"]["url"] = serde_json::json!("not a URL");
        let dto: OwnedVaultDto = serde_json::from_value(value).unwrap();

        assert_eq!(
            Vault::from_dto(dto).err(),
            Some(PersistenceError::Validation(ValidationError::InvalidUrl))
        );
    }

    #[test]
    fn rejects_duplicate_tags_in_persisted_data() {
        let mut vault = create_vault();
        let collection_id = vault.add_collection("Personal".to_string(), None).unwrap();
        let entry_id = create_password_entry(&mut vault, collection_id);
        vault
            .update_entry_metadata(
                entry_id,
                "GitHub".to_string(),
                None,
                vec!["code".to_string()],
            )
            .unwrap();
        let mut value = serde_json::to_value(vault.to_dto()).unwrap();
        value["entries"][0]["tags"] = serde_json::json!(["code", " code "]);
        let dto: OwnedVaultDto = serde_json::from_value(value).unwrap();

        assert_eq!(
            Vault::from_dto(dto).err(),
            Some(PersistenceError::Validation(ValidationError::DuplicateTag))
        );
    }

    #[test]
    fn rejects_entry_referencing_missing_collection_in_persisted_data() {
        let mut vault = create_vault();
        let collection_id = vault.add_collection("Personal".to_string(), None).unwrap();
        create_password_entry(&mut vault, collection_id);
        let mut value = serde_json::to_value(vault.to_dto()).unwrap();
        value["entries"][0]["collection_id"] = serde_json::json!(Uuid::new_v4());
        let dto: OwnedVaultDto = serde_json::from_value(value).unwrap();

        assert_eq!(
            Vault::from_dto(dto).err(),
            Some(PersistenceError::MissingEntryCollection)
        );
    }
}
