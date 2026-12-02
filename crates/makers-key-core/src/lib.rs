use std::collections::HashMap;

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

#[derive(Debug, PartialEq, Eq)]
pub enum VaultError {
    CollectionNotFound,
    ParentCollectionCannotHaveParent,
    CollectionNotEmpty,
    EntryNotFound,
}

// -----------------------------------------------------------------------------
// Collections
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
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
// Entries
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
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

#[derive(Clone, PartialEq, Eq)]
pub struct PasswordEntry {
    username: String,
    password: String,
    url: Option<String>,
    notes: Option<String>,
}

impl std::fmt::Debug for PasswordEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PasswordEntry")
            .field("username", &self.username)
            .field("password", &"[REDACTED]")
            .field("url", &self.url)
            .field("notes", &self.notes)
            .finish()
    }
}

impl PasswordEntry {
    pub fn new(
        username: String,
        password: String,
        url: Option<String>,
        notes: Option<String>,
    ) -> Self {
        Self {
            username,
            password,
            url,
            notes,
        }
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryContent {
    Password(PasswordEntry),
}

#[derive(Debug, Clone, PartialEq, Eq)]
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
    pub fn new(name: String) -> Self {
        Self {
            id: VaultId::new(),
            name,
            collections: HashMap::new(),
            entries: HashMap::new(),
        }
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

    pub fn add_collection(
        &mut self,
        name: String,
        parent_id: Option<CollectionId>,
    ) -> Result<CollectionId, VaultError> {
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

    pub fn remove_collection(
        &mut self,
        collection_id: CollectionId,
    ) -> Result<Collection, VaultError> {
        if !self.collections.contains_key(&collection_id) {
            return Err(VaultError::CollectionNotFound);
        }

        let contains_entries = self
            .entries
            .values()
            .any(|entry| entry.metadata.collection_id == collection_id);

        let contains_child_collections = self
            .collections
            .values()
            .any(|collection| collection.parent_id == Some(collection_id));

        if contains_entries || contains_child_collections {
            return Err(VaultError::CollectionNotEmpty);
        }

        self.collections
            .remove(&collection_id)
            .ok_or(VaultError::CollectionNotFound)
    }

    pub fn add_password_entry(
        &mut self,
        collection_id: CollectionId,
        title: String,
        password_entry: PasswordEntry,
    ) -> Result<EntryId, VaultError> {
        if !self.collections.contains_key(&collection_id) {
            return Err(VaultError::CollectionNotFound);
        }

        let id = EntryId::new();

        let metadata = EntryMetadata {
            id,
            collection_id,
            title,
            description: None,
            tags: Vec::new(),
        };

        let entry = Entry {
            metadata,
            content: EntryContent::Password(password_entry),
        };

        self.entries.insert(id, entry);

        Ok(id)
    }

    pub fn remove_entry(&mut self, entry_id: EntryId) -> Result<Entry, VaultError> {
        self.entries
            .remove(&entry_id)
            .ok_or(VaultError::EntryNotFound)
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn create_password_entry() -> PasswordEntry {
        PasswordEntry::new(
            "user@example.com".to_string(),
            "super-secret".to_string(),
            None,
            None,
        )
    }

    #[test]
    fn creates_vault() {
        let vault = Vault::new("Personal".to_string());

        assert_eq!(vault.name(), "Personal");
        assert_eq!(vault.collections().count(), 0);
        assert_eq!(vault.entries().count(), 0);
    }

    #[test]
    fn creates_root_collection() {
        let mut vault = Vault::new("Personal".to_string());

        let result = vault.add_collection("General".to_string(), None);

        assert!(result.is_ok());
        assert_eq!(vault.collections().count(), 1);
    }

    #[test]
    fn creates_nested_collection() {
        let mut vault = Vault::new("Personal".to_string());

        let parent_id = vault.add_collection("Personal".to_string(), None).unwrap();

        let child_id = vault
            .add_collection("Social media".to_string(), Some(parent_id))
            .unwrap();

        let child = vault.collections.get(&child_id).unwrap();

        assert_eq!(child.parent_id(), Some(parent_id));
    }

    #[test]
    fn rejects_third_collection_level() {
        let mut vault = Vault::new("Personal".to_string());

        let root_id = vault.add_collection("Root".to_string(), None).unwrap();

        let child_id = vault
            .add_collection("Child".to_string(), Some(root_id))
            .unwrap();

        let result = vault.add_collection("Grandchild".to_string(), Some(child_id));

        assert_eq!(result, Err(VaultError::ParentCollectionCannotHaveParent));
    }

    #[test]
    fn rejects_entry_without_existing_collection() {
        let mut vault = Vault::new("Personal".to_string());

        let result = vault.add_password_entry(
            CollectionId::new(),
            "Example".to_string(),
            create_password_entry(),
        );

        assert_eq!(result, Err(VaultError::CollectionNotFound));
    }

    #[test]
    fn removes_entry_from_current_state() {
        let mut vault = Vault::new("Personal".to_string());

        let collection_id = vault.add_collection("General".to_string(), None).unwrap();

        let entry_id = vault
            .add_password_entry(
                collection_id,
                "Example".to_string(),
                create_password_entry(),
            )
            .unwrap();

        assert_eq!(vault.entries().count(), 1);

        let result = vault.remove_entry(entry_id);

        assert!(result.is_ok());
        assert_eq!(vault.entries().count(), 0);
    }

    #[test]
    fn password_is_not_exposed_in_debug_output() {
        let password_entry = create_password_entry();
        let debug_output = format!("{password_entry:?}");

        assert!(!debug_output.contains("super-secret"));
        assert!(debug_output.contains("[REDACTED]"));
    }

    #[test]
    fn removes_empty_collection() {
        let mut vault = Vault::new("Personal".to_string());

        let collection_id = vault.add_collection("Temporary".to_string(), None).unwrap();

        let result = vault.remove_collection(collection_id);

        assert!(result.is_ok());
        assert_eq!(vault.collections().count(), 0);
    }

    #[test]
    fn rejects_removing_collection_with_entries() {
        let mut vault = Vault::new("Personal".to_string());

        let collection_id = vault.add_collection("Personal".to_string(), None).unwrap();

        vault
            .add_password_entry(
                collection_id,
                "Example".to_string(),
                create_password_entry(),
            )
            .unwrap();

        let result = vault.remove_collection(collection_id);

        assert_eq!(result, Err(VaultError::CollectionNotEmpty));
        assert_eq!(vault.collections().count(), 1);
        assert_eq!(vault.entries().count(), 1);
    }

    #[test]
    fn rejects_removing_collection_with_child_collections() {
        let mut vault = Vault::new("Personal".to_string());

        let parent_id = vault.add_collection("Parent".to_string(), None).unwrap();

        vault
            .add_collection("Child".to_string(), Some(parent_id))
            .unwrap();

        let result = vault.remove_collection(parent_id);

        assert_eq!(result, Err(VaultError::CollectionNotEmpty));
        assert_eq!(vault.collections().count(), 2);
    }
}
