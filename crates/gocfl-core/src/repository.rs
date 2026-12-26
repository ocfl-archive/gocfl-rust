/*
 * Copyright 2026 University Library Basel
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

//! High-level repository facade for interacting with an OCFL Storage Root and its contained Objects.
//!
//! The [`OcflRepository`] facade is modeled after the `ocfl-java` / `gocfl` repository architecture.
//! It provides developer-friendly abstractions for managing object lifecycles, transactional updates,
//! direct file reads, bulk ingestion, and repository-wide validation.

use std::path::Path;
use std::sync::Arc;

use filesystem_core::{ReadOnlyFileSystem, WritableFileSystem};
use gocfl_utils::{normalize_ocfl_path, DigestAlgorithm};
use serde::{Deserialize, Serialize};

use crate::error::{OcflError, Result};
use crate::extension::{ExtensionManager, StorageLayoutExtension};
use crate::fs_util;
use crate::object::{OcflObject, VersionBuilder};
use crate::spec::{Inventory, OcflVersion, User};
use crate::storageroot::StorageRoot;
use crate::validation::ValidationReport;

/// Commit-level metadata when creating or updating an OCFL object version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionInfo {
    /// Human-readable message describing the changes in this version.
    pub message: Option<String>,
    /// Name of the user or agent authoring this version.
    pub user_name: Option<String>,
    /// URI or email address of the author (e.g. `alice@example.org` or `mailto:alice@example.org`).
    pub user_address: Option<String>,
    /// Optional ISO 8601 creation timestamp. If omitted, the current UTC time is used.
    pub created: Option<String>,
}

impl VersionInfo {
    /// Creates a new, empty [`VersionInfo`].
    pub fn new() -> Self {
        Self {
            message: None,
            user_name: None,
            user_address: None,
            created: None,
        }
    }

    /// Sets the commit message.
    pub fn with_message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// Sets the user name and optional address.
    pub fn with_user(mut self, name: impl Into<String>, address: Option<String>) -> Self {
        self.user_name = Some(name.into());
        self.user_address = address;
        self
    }

    /// Sets an explicit creation timestamp.
    pub fn with_created(mut self, created: impl Into<String>) -> Self {
        self.created = Some(created.into());
        self
    }
}

impl Default for VersionInfo {
    fn default() -> Self {
        Self {
            message: Some("Auto-commit".to_string()),
            user_name: Some("gocfl".to_string()),
            user_address: Some("gocfl@localhost".to_string()),
            created: None,
        }
    }
}

/// Structured summary information and metadata about an OCFL object.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectDetails {
    /// The unique identifier of the OCFL object.
    pub id: String,
    /// The OCFL specification version used by this object.
    pub ocfl_version: OcflVersion,
    /// The version string of the current HEAD version (e.g. "v1", "v2").
    pub head: String,
    /// Cryptographic digest algorithm used for the object inventory manifest.
    pub digest_algorithm: DigestAlgorithm,
    /// All version identifiers present in the object history.
    pub versions: Vec<String>,
    /// Logical paths of all files in the current HEAD version.
    pub files: Vec<String>,
    /// Relative path to the object directory within the storage root filesystem.
    pub path: String,
}

/// Fluent updater for staging file changes within a transactional [`OcflRepository::update_object`] callback.
pub struct ObjectUpdater<'a> {
    _object: &'a OcflObject,
    builder: VersionBuilder,
}

impl<'a> ObjectUpdater<'a> {
    /// Adds or replaces in-memory byte content at `logical_path`.
    pub fn add_bytes(&mut self, logical_path: impl Into<String>, bytes: Vec<u8>) -> &mut Self {
        let builder = std::mem::replace(&mut self.builder, VersionBuilder::new(self._object, None, None));
        self.builder = builder.add_bytes(logical_path, bytes);
        self
    }

    /// Adds or replaces a file from a local filesystem path at `logical_path`.
    pub fn add_file(
        &mut self,
        logical_path: impl Into<String>,
        source_path: impl AsRef<Path>,
    ) -> Result<&mut Self> {
        let p = source_path.as_ref().to_path_buf();
        if !p.exists() {
            return Err(OcflError::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("Source file '{}' not found", p.display()),
            )));
        }
        let builder = std::mem::replace(&mut self.builder, VersionBuilder::new(self._object, None, None));
        self.builder = builder.add_file(logical_path, p);
        Ok(self)
    }

    /// Recursively stages all files from `dir_path` into the object version.
    pub fn add_directory(
        &mut self,
        dir_path: impl AsRef<Path>,
        prefix: Option<&str>,
    ) -> Result<&mut Self> {
        let builder = std::mem::replace(&mut self.builder, VersionBuilder::new(self._object, None, None));
        self.builder = builder.add_directory(dir_path.as_ref(), prefix)?;
        Ok(self)
    }

    /// Removes a file from the logical state of the new version.
    pub fn delete_file(&mut self, logical_path: &str) -> &mut Self {
        let builder = std::mem::replace(&mut self.builder, VersionBuilder::new(self._object, None, None));
        self.builder = builder.remove_file(logical_path);
        self
    }

    /// Removes a file from the logical state of the new version (alias for `delete_file`).
    pub fn remove_file(&mut self, logical_path: &str) -> &mut Self {
        self.delete_file(logical_path)
    }

    /// Moves or renames a logical file within the version state from `source_logical_path` to `dest_logical_path`.
    pub fn rename_file(
        &mut self,
        source_logical_path: &str,
        dest_logical_path: &str,
    ) -> Result<&mut Self> {
        let builder = std::mem::replace(&mut self.builder, VersionBuilder::new(self._object, None, None));
        self.builder = builder.rename_file(source_logical_path, dest_logical_path)?;
        Ok(self)
    }
}

/// Common trait for high-level OCFL repository operations.
pub trait Repository: Send + Sync {
    /// Checks whether an object with the given ID exists within the storage root.
    fn contains_object(&self, id: &str) -> Result<bool>;

    /// Retrieves summary structure details, HEAD version number, digest algorithm, and version files.
    fn describe_object(&self, id: &str) -> Result<ObjectDetails>;

    /// Retrieves the parsed root inventory for the specified object ID.
    fn get_inventory(&self, id: &str) -> Result<Inventory>;

    /// Ingests an entire directory tree as an object with the given ID.
    fn put_object(&self, id: &str, source_dir: &Path, info: Option<VersionInfo>) -> Result<String>;

    /// Extracts the logical file tree of the specified version (or HEAD) into `dest_dir`.
    fn get_object(&self, id: &str, dest_dir: &Path, version: Option<&str>) -> Result<()>;

    /// Reads raw bytes of a single logical file from the object's HEAD version.
    fn read_file(&self, id: &str, logical_path: &str) -> Result<Vec<u8>>;

    /// Reads raw bytes of a single logical file from a specific object version (or HEAD).
    fn read_file_version(&self, id: &str, logical_path: &str, version: Option<&str>) -> Result<Vec<u8>>;

    /// Discovers and returns a list of all object IDs stored within the repository.
    fn list_object_ids(&self) -> Result<Vec<String>>;

    /// Validates a single object against the OCFL specification rules and checksum fixity.
    fn validate_object(&self, id: &str) -> Result<ValidationReport>;

    /// Validates the storage root structure and all contained OCFL objects.
    fn validate_repository(&self) -> Result<ValidationReport>;

    /// Permanently deletes an object directory and all its versions from the storage root.
    fn purge_object(&self, id: &str) -> Result<()>;

    /// Returns a reference to the underlying [`StorageRoot`].
    fn storage_root(&self) -> &StorageRoot;
}

/// High-level developer experience facade for interacting with an OCFL Storage Root.
#[derive(Clone)]
pub struct OcflRepository {
    storage_root: StorageRoot,
    default_digest_algorithm: DigestAlgorithm,
    default_version: OcflVersion,
    upgrade_on_write: bool,
}

impl OcflRepository {
    /// Wraps an existing [`StorageRoot`] in a high-level [`OcflRepository`].
    pub fn new(storage_root: StorageRoot) -> Self {
        let version = storage_root.version();
        Self {
            storage_root,
            default_digest_algorithm: DigestAlgorithm::Sha512,
            default_version: version,
            upgrade_on_write: false,
        }
    }

    /// Initializes a new storage root and returns an [`OcflRepository`] instance.
    pub fn init(
        write_fs: Arc<dyn WritableFileSystem>,
        base_path: impl Into<String>,
        version: OcflVersion,
        layout: Option<Arc<dyn StorageLayoutExtension>>,
        extension_manager: ExtensionManager,
    ) -> Result<Self> {
        let root = StorageRoot::init(write_fs, base_path, version, layout, extension_manager)?;
        Ok(Self::new(root))
    }

    /// Loads an existing storage root from `read_fs` (with optional `write_fs`) and wraps it in an [`OcflRepository`].
    pub fn load(
        read_fs: Arc<dyn ReadOnlyFileSystem>,
        write_fs: Option<Arc<dyn WritableFileSystem>>,
        base_path: impl Into<String>,
        extension_manager: ExtensionManager,
    ) -> Result<Self> {
        let root = StorageRoot::load(read_fs, write_fs, base_path, extension_manager)?;
        Ok(Self::new(root))
    }

    /// Configures the default digest algorithm used when creating new objects (defaults to SHA-512).
    pub fn with_default_digest_algorithm(mut self, algo: DigestAlgorithm) -> Self {
        self.default_digest_algorithm = algo;
        self
    }

    /// Configures the default OCFL specification version for new objects.
    pub fn with_default_version(mut self, version: OcflVersion) -> Self {
        self.default_version = version;
        self
    }

    /// Configures whether objects should be upgraded to the storage root's OCFL version on modification.
    pub fn with_upgrade_on_write(mut self, upgrade: bool) -> Self {
        self.upgrade_on_write = upgrade;
        self
    }

    /// Returns a mutable reference to the underlying [`StorageRoot`].
    pub fn storage_root_mut(&mut self) -> &mut StorageRoot {
        &mut self.storage_root
    }

    /// Executes a transactional modification on the specified object using a callback.
    ///
    /// If the object does not exist, it is initialized automatically. Inside `update_fn`, callers
    /// can add, replace, rename, or delete files via [`ObjectUpdater`]. The changes are committed
    /// as a new version when `update_fn` succeeds and returns the new HEAD version identifier (e.g. "v1", "v2").
    pub fn update_object<F>(
        &self,
        id: &str,
        info: Option<VersionInfo>,
        update_fn: F,
    ) -> Result<String>
    where
        F: FnOnce(&mut ObjectUpdater) -> Result<()>,
    {
        let obj_path = self.storage_root.get_object_path(id)?;
        let read_fs = self.storage_root.read_fs().as_ref();
        let inv_path = fs_util::join_path(&obj_path, "inventory.json");
        let mut object = if fs_util::exists(read_fs, &obj_path) && fs_util::exists(read_fs, &inv_path) {
            self.storage_root.open_object(id)?
        } else {
            self.storage_root.create_object(
                id,
                self.default_digest_algorithm,
                None,
            )?
        };

        let version_info = info.unwrap_or_default();
        let user = match (version_info.user_name, version_info.user_address) {
            (Some(name), addr) => Some(User::new(name, addr)),
            (None, Some(addr)) => Some(User::new("gocfl", Some(addr))),
            (None, None) => Some(User::new("gocfl", Some("gocfl@localhost".to_string()))),
        };

        let mut builder = object.start_version(user, version_info.message);
        if let Some(created) = version_info.created {
            builder = builder.set_created(created);
        }

        let mut updater = ObjectUpdater {
            _object: &object,
            builder,
        };

        update_fn(&mut updater)?;

        let head = object.commit_version(updater.builder)?;
        Ok(head)
    }
}

impl Repository for OcflRepository {
    fn contains_object(&self, id: &str) -> Result<bool> {
        let obj_path = self.storage_root.get_object_path(id)?;
        let read_fs = self.storage_root.read_fs().as_ref();
        if !fs_util::exists(read_fs, &obj_path) {
            return Ok(false);
        }
        let has_inventory = fs_util::exists(read_fs, &fs_util::join_path(&obj_path, "inventory.json"));
        Ok(has_inventory)
    }

    fn describe_object(&self, id: &str) -> Result<ObjectDetails> {
        let obj = self.storage_root.open_object(id)?;
        let inv = obj.inventory();
        let head_version = inv.versions.get(&inv.head);
        let mut files = Vec::new();
        if let Some(hv) = head_version {
            for paths in hv.state.values() {
                for p in paths {
                    files.push(p.clone());
                }
            }
        }
        files.sort();

        let versions: Vec<String> = inv.versions.keys().cloned().collect();

        Ok(ObjectDetails {
            id: inv.id.clone(),
            ocfl_version: obj.version(),
            head: inv.head.clone(),
            digest_algorithm: inv.digest_algorithm,
            versions,
            files,
            path: obj.path().to_string(),
        })
    }

    fn get_inventory(&self, id: &str) -> Result<Inventory> {
        let obj = self.storage_root.open_object(id)?;
        Ok(obj.inventory().clone())
    }

    fn put_object(&self, id: &str, source_dir: &Path, info: Option<VersionInfo>) -> Result<String> {
        self.update_object(id, info, |updater| {
            updater.add_directory(source_dir, None)?;
            Ok(())
        })
    }

    fn get_object(&self, id: &str, dest_dir: &Path, version: Option<&str>) -> Result<()> {
        let obj = self.storage_root.open_object(id)?;
        obj.extract(version, dest_dir)
    }

    fn read_file(&self, id: &str, logical_path: &str) -> Result<Vec<u8>> {
        self.read_file_version(id, logical_path, None)
    }

    fn read_file_version(&self, id: &str, logical_path: &str, version: Option<&str>) -> Result<Vec<u8>> {
        let obj = self.storage_root.open_object(id)?;
        let inv = obj.inventory();
        let v_id = version.unwrap_or(&inv.head);

        let ver = inv
            .versions
            .get(v_id)
            .ok_or_else(|| OcflError::VersionNotFound(v_id.to_string()))?;

        let norm_path = normalize_ocfl_path(logical_path);

        let mut target_digest = None;
        for (digest, paths) in &ver.state {
            if paths.iter().any(|p| normalize_ocfl_path(p) == norm_path) {
                target_digest = Some(digest);
                break;
            }
        }

        let digest = target_digest.ok_or_else(|| OcflError::FileNotFound {
            id: id.to_string(),
            path: logical_path.to_string(),
            version: v_id.to_string(),
        })?;

        let manifest_paths = inv
            .manifest
            .get(digest)
            .ok_or_else(|| OcflError::General(format!("Digest '{}' missing from manifest", digest)))?;

        let rel_path = manifest_paths
            .first()
            .ok_or_else(|| OcflError::General("Empty manifest paths".to_string()))?;

        let full_path = fs_util::join_path(obj.path(), rel_path);
        let bytes = obj.read_fs().read_file(&full_path)?;
        Ok(bytes)
    }

    fn list_object_ids(&self) -> Result<Vec<String>> {
        let obj_paths = self.storage_root.list_objects()?;
        let mut ids = Vec::new();

        for p in obj_paths {
            if let Ok(obj) = OcflObject::load(self.storage_root.read_fs().clone(), None, p) {
                ids.push(obj.inventory().id.clone());
            }
        }

        ids.sort();
        Ok(ids)
    }

    fn validate_object(&self, id: &str) -> Result<ValidationReport> {
        let obj = self.storage_root.open_object(id)?;
        obj.validate()
    }

    fn validate_repository(&self) -> Result<ValidationReport> {
        self.storage_root.validate()
    }

    fn purge_object(&self, id: &str) -> Result<()> {
        let obj_path = self.storage_root.get_object_path(id)?;
        let write_fs = self
            .storage_root
            .write_fs()
            .ok_or_else(|| OcflError::ReadOnly(obj_path.clone()))?;
        if fs_util::exists(self.storage_root.read_fs().as_ref(), &obj_path) {
            fs_util::remove_dir_all(write_fs.as_ref(), &obj_path)?;
        }
        Ok(())
    }

    fn storage_root(&self) -> &StorageRoot {
        &self.storage_root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use filesystem_core::LocalFileSystem;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_ocfl_repository_lifecycle() {
        let dir = tempdir().unwrap();
        let fs: Arc<dyn WritableFileSystem> = Arc::new(LocalFileSystem::new(dir.path()).unwrap());

        let manager = ExtensionManager::new();
        let repo = OcflRepository::init(
            fs,
            "repo",
            OcflVersion::V1_1,
            None,
            manager.clone(),
        )
        .unwrap();

        assert!(!repo.contains_object("item-001").unwrap());

        // 1. Create object with v1 via update_object
        let info_v1 = VersionInfo::new()
            .with_message("Initial deposit")
            .with_user("Archivist", Some("archivist@test.org".to_string()));

        let head1 = repo
            .update_object("item-001", Some(info_v1), |updater| {
                updater.add_bytes("docs/readme.md", b"# Archival Item 001\n".to_vec());
                updater.add_bytes("data/record.xml", b"<record>Data</record>".to_vec());
                Ok(())
            })
            .unwrap();

        assert_eq!(head1, "v1");
        assert!(repo.contains_object("item-001").unwrap());

        // 2. Read files from HEAD
        let readme = repo.read_file("item-001", "docs/readme.md").unwrap();
        assert_eq!(readme, b"# Archival Item 001\n");

        // 3. Update object to v2 (rename readme, update record, delete nothing)
        let info_v2 = VersionInfo::new()
            .with_message("Rename readme and add summary")
            .with_user("Curator", None);

        let head2 = repo
            .update_object("item-001", Some(info_v2), |updater| {
                updater.rename_file("docs/readme.md", "README.md")?;
                updater.add_bytes("summary.txt", b"Summary content".to_vec());
                Ok(())
            })
            .unwrap();

        assert_eq!(head2, "v2");

        // Check v2 state
        let summary = repo.read_file("item-001", "summary.txt").unwrap();
        assert_eq!(summary, b"Summary content");
        let renamed_readme = repo.read_file("item-001", "README.md").unwrap();
        assert_eq!(renamed_readme, b"# Archival Item 001\n");

        // Check historical read from v1
        let v1_readme = repo.read_file_version("item-001", "docs/readme.md", Some("v1")).unwrap();
        assert_eq!(v1_readme, b"# Archival Item 001\n");

        // 4. Describe object
        let details = repo.describe_object("item-001").unwrap();
        assert_eq!(details.id, "item-001");
        assert_eq!(details.head, "v2");
        assert_eq!(details.versions, vec!["v1".to_string(), "v2".to_string()]);
        assert!(details.files.contains(&"README.md".to_string()));
        assert!(details.files.contains(&"summary.txt".to_string()));
        assert!(details.files.contains(&"data/record.xml".to_string()));
        assert!(!details.files.contains(&"docs/readme.md".to_string()));

        // 5. PutObject with folder
        let source_dir = dir.path().join("source_folder");
        fs::create_dir_all(source_dir.join("sub")).unwrap();
        fs::write(source_dir.join("sub/file.txt"), b"bulk content").unwrap();

        let head_bulk = repo.put_object("item-002", &source_dir, None).unwrap();
        assert_eq!(head_bulk, "v1");
        assert!(repo.contains_object("item-002").unwrap());

        let bulk_file = repo.read_file("item-002", "sub/file.txt").unwrap();
        assert_eq!(bulk_file, b"bulk content");

        // 6. List object IDs
        let object_ids = repo.list_object_ids().unwrap();
        assert_eq!(object_ids, vec!["item-001".to_string(), "item-002".to_string()]);

        // 7. Extract object
        let extract_dir = dir.path().join("extracted");
        repo.get_object("item-001", &extract_dir, Some("v2")).unwrap();
        assert!(extract_dir.join("README.md").exists());
        assert!(extract_dir.join("summary.txt").exists());

        // 8. Validate repository
        let report = repo.validate_repository().unwrap();
        assert!(report.is_valid(), "Report errors: {:?}", report.errors);

        // 9. Purge object
        repo.purge_object("item-002").unwrap();
        assert!(!repo.contains_object("item-002").unwrap());
    }

    #[test]
    fn test_read_only_repository() {
        let dir = tempdir().unwrap();
        let rw_fs: Arc<dyn WritableFileSystem> = Arc::new(LocalFileSystem::new(dir.path()).unwrap());

        let manager = ExtensionManager::new();
        let rw_repo = OcflRepository::init(
            rw_fs,
            "repo",
            OcflVersion::V1_1,
            None,
            manager.clone(),
        )
        .unwrap();

        rw_repo
            .update_object("item-ro", None, |updater| {
                updater.add_bytes("hello.txt", b"read-only test".to_vec());
                Ok(())
            })
            .unwrap();

        let ro_fs: Arc<dyn ReadOnlyFileSystem> =
            Arc::new(LocalFileSystem::with_read_only(dir.path(), true).unwrap());
        let ro_repo = OcflRepository::load(ro_fs, None, "repo", manager).unwrap();

        assert!(ro_repo.contains_object("item-ro").unwrap());
        assert_eq!(ro_repo.read_file("item-ro", "hello.txt").unwrap(), b"read-only test");
        assert!(ro_repo.validate_repository().unwrap().is_valid());

        assert!(matches!(
            ro_repo.update_object("item-ro", None, |updater| {
                updater.add_bytes("new.txt", b"should fail".to_vec());
                Ok(())
            }),
            Err(OcflError::ReadOnly(_))
        ));
        assert!(matches!(
            ro_repo.purge_object("item-ro"),
            Err(OcflError::ReadOnly(_))
        ));
        assert!(matches!(
            ro_repo.storage_root().create_object("item-new", DigestAlgorithm::Sha512, None),
            Err(OcflError::ReadOnly(_))
        ));
    }
}
