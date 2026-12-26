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
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use filesystem_core::{ReadOnlyFileSystem, WritableFileSystem};
use gocfl_utils::{
    normalize_ocfl_path, now_ocfl_datetime, validate_ocfl_path, DigestAlgorithm,
};
use walkdir::WalkDir;

use crate::error::{OcflError, Result};
use crate::fs_util;
use crate::spec::{Inventory, Namaste, OcflVersion, User, Version, VersionId};
use crate::validation::ValidationReport;

/// An OCFL Object instance managing inventory, versions, and validation.
#[derive(Clone)]
pub struct OcflObject {
    read_fs: Arc<dyn ReadOnlyFileSystem>,
    write_fs: Option<Arc<dyn WritableFileSystem>>,
    base_path: String,
    version: OcflVersion,
    inventory: Inventory,
}

impl fmt::Debug for OcflObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OcflObject")
            .field("base_path", &self.base_path)
            .field("writable", &self.write_fs.is_some())
            .field("version", &self.version)
            .field("inventory", &self.inventory)
            .finish()
    }
}

impl OcflObject {
    /// Initializes a brand new OCFL Object at `base_path` inside `write_fs`.
    pub fn init(
        write_fs: Arc<dyn WritableFileSystem>,
        base_path: impl Into<String>,
        id: impl Into<String>,
        version: OcflVersion,
        digest_algorithm: DigestAlgorithm,
        content_directory: Option<String>,
    ) -> Result<Self> {
        let base_path = fs_util::normalize_rel_path(&base_path.into());
        if fs_util::exists(write_fs.as_ref(), &base_path) {
            if !write_fs.is_empty(&base_path)? {
                return Err(OcflError::ObjectAlreadyExists(base_path));
            }
        } else {
            write_fs.mkdir(&base_path)?;
        }

        // Write Namaste declaration
        Namaste::write_object(write_fs.as_ref(), &base_path, version)?;

        let inventory = Inventory::new(id, version, digest_algorithm, content_directory);
        let read_fs = fs_util::as_read_fs(write_fs.clone());

        Ok(Self {
            read_fs,
            write_fs: Some(write_fs),
            base_path,
            version,
            inventory,
        })
    }

    /// Loads an existing OCFL object from `read_fs` (with optional `write_fs` for mutations).
    pub fn load(
        read_fs: Arc<dyn ReadOnlyFileSystem>,
        write_fs: Option<Arc<dyn WritableFileSystem>>,
        base_path: impl Into<String>,
    ) -> Result<Self> {
        let base_path = fs_util::normalize_rel_path(&base_path.into());
        if !fs_util::exists(read_fs.as_ref(), &base_path) {
            return Err(OcflError::ObjectNotFound(base_path.clone(), base_path));
        }

        let version = Namaste::read_object(read_fs.as_ref(), &base_path)?;
        let inventory_path = fs_util::join_path(&base_path, "inventory.json");
        if !fs_util::exists(read_fs.as_ref(), &inventory_path) {
            return Err(OcflError::InvalidInventory {
                id: base_path,
                reason: "Missing root inventory.json".to_string(),
            });
        }

        let inv_data = fs_util::read_to_string(read_fs.as_ref(), &inventory_path)?;
        let inventory = Inventory::from_json(&inv_data)?;

        // Verify sidecar digest
        let sidecar_filename = format!("inventory.json.{}", inventory.digest_algorithm.as_str());
        let sidecar_path = fs_util::join_path(&base_path, &sidecar_filename);
        if !fs_util::exists(read_fs.as_ref(), &sidecar_path) {
            return Err(OcflError::InvalidInventory {
                id: inventory.id.clone(),
                reason: format!("Missing root inventory sidecar '{}'", sidecar_filename),
            });
        }

        let sidecar_content = fs_util::read_to_string(read_fs.as_ref(), &sidecar_path)?;
        let expected_digest = sidecar_content.split_whitespace().next().unwrap_or("");
        let actual_digest = inventory.digest_algorithm.digest_bytes(inv_data.as_bytes());

        if !expected_digest.eq_ignore_ascii_case(&actual_digest) {
            return Err(OcflError::SidecarDigestMismatch {
                expected: expected_digest.to_string(),
                calculated: actual_digest,
            });
        }

        Ok(Self {
            read_fs,
            write_fs,
            base_path,
            version,
            inventory,
        })
    }

    pub fn read_fs(&self) -> &Arc<dyn ReadOnlyFileSystem> {
        &self.read_fs
    }

    pub fn write_fs(&self) -> Option<&Arc<dyn WritableFileSystem>> {
        self.write_fs.as_ref()
    }

    pub fn is_writable(&self) -> bool {
        self.write_fs.is_some()
    }

    pub fn path(&self) -> &str {
        &self.base_path
    }

    pub fn version(&self) -> OcflVersion {
        self.version
    }

    pub fn inventory(&self) -> &Inventory {
        &self.inventory
    }

    /// Prepares a new version builder.
    pub fn start_version(&self, user: Option<User>, message: Option<String>) -> VersionBuilder {
        VersionBuilder::new(self, user, message)
    }

    /// Commits a version builder into this object, writing content files and updating inventory.
    pub fn commit_version(&mut self, builder: VersionBuilder) -> Result<String> {
        let write_fs = self
            .write_fs
            .as_ref()
            .ok_or_else(|| OcflError::ReadOnly(self.base_path.clone()))?;

        let is_first_version = self.inventory.versions.is_empty();
        let version_str = if is_first_version {
            "v1".to_string()
        } else {
            let current_head = VersionId::parse(&self.inventory.head)?;
            current_head.next().to_string()
        };

        let version_dir = fs_util::join_path(&self.base_path, &version_str);
        let content_dir_name = self.inventory.content_directory_name().to_string();
        let content_dir = fs_util::join_path(&version_dir, &content_dir_name);
        write_fs.mkdir(&content_dir)?;

        let mut new_state: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let digest_algo = self.inventory.digest_algorithm;

        for (logical_path, source) in builder.staged_files {
            validate_ocfl_path(&logical_path)?;

            let (file_digest, source_payload) = match source {
                StagedFileSource::Path(src_path) => {
                    let file = File::open(&src_path)?;
                    let digest = digest_algo.digest_reader(file)?;
                    (digest, StagedFilePayload::Path(src_path))
                }
                StagedFileSource::Bytes(bytes) => {
                    let digest = digest_algo.digest_bytes(&bytes);
                    (digest, StagedFilePayload::Bytes(bytes))
                }
                StagedFileSource::InheritedDigest(digest) => (digest, StagedFilePayload::Inherited),
            };

            // Check if this digest is already present in the manifest (deduplication)
            let already_in_manifest = self.inventory.manifest.contains_key(&file_digest);
            if !already_in_manifest {
                // Must write to content directory
                let rel_manifest_path = format!("{}/{}/{}", version_str, content_dir_name, logical_path);
                let target_file_path = fs_util::join_path(&self.base_path, &rel_manifest_path);
                let parent = fs_util::parent_of(&target_file_path);
                if !parent.is_empty() {
                    write_fs.mkdir(parent)?;
                }

                match source_payload {
                    StagedFilePayload::Path(src_path) => {
                        let mut src_file = File::open(&src_path)?;
                        let mut dst_writer = write_fs.create(&target_file_path)?;
                        io::copy(&mut src_file, &mut dst_writer)?;
                    }
                    StagedFilePayload::Bytes(bytes) => {
                        write_fs.write_file(&target_file_path, &bytes)?;
                    }
                    StagedFilePayload::Inherited => {}
                }

                self.inventory
                    .manifest
                    .entry(file_digest.clone())
                    .or_default()
                    .push(rel_manifest_path);
            }

            new_state
                .entry(file_digest)
                .or_default()
                .push(logical_path);
        }

        // Add version to inventory
        let version_entry = Version::new(
            builder.created.unwrap_or_else(now_ocfl_datetime),
            new_state,
            builder.message,
            builder.user,
        );

        self.inventory.head = version_str.clone();
        self.inventory.versions.insert(version_str.clone(), version_entry);

        // Serialize and write inventory.json and sidecar in version dir and root
        let inv_json = self.inventory.to_json_pretty()?;
        let inv_digest = digest_algo.digest_bytes(inv_json.as_bytes());
        let sidecar_filename = format!("inventory.json.{}", digest_algo.as_str());
        let sidecar_content = format!("{}  inventory.json\n", inv_digest);

        // Write version inventory
        fs_util::write_str(
            write_fs.as_ref(),
            &fs_util::join_path(&version_dir, "inventory.json"),
            &inv_json,
        )?;
        fs_util::write_str(
            write_fs.as_ref(),
            &fs_util::join_path(&version_dir, &sidecar_filename),
            &sidecar_content,
        )?;

        // Write root inventory
        fs_util::write_str(
            write_fs.as_ref(),
            &fs_util::join_path(&self.base_path, "inventory.json"),
            &inv_json,
        )?;
        fs_util::write_str(
            write_fs.as_ref(),
            &fs_util::join_path(&self.base_path, &sidecar_filename),
            &sidecar_content,
        )?;

        Ok(version_str)
    }

    /// Extracts files of a specific version (or HEAD) into target_dir on the local filesystem.
    pub fn extract(&self, version_str: Option<&str>, target_dir: &Path) -> Result<()> {
        let v_id = version_str.unwrap_or(&self.inventory.head);
        let version = self
            .inventory
            .versions
            .get(v_id)
            .ok_or_else(|| OcflError::VersionNotFound(v_id.to_string()))?;

        fs::create_dir_all(target_dir)?;

        for (digest, logical_paths) in &version.state {
            let manifest_paths = self
                .inventory
                .manifest
                .get(digest)
                .ok_or_else(|| OcflError::General(format!("Digest {} not found in manifest", digest)))?;

            let src_rel_path = manifest_paths
                .first()
                .ok_or_else(|| OcflError::General("Empty manifest paths for digest".to_string()))?;

            let src_full_path = fs_util::join_path(&self.base_path, src_rel_path);

            for logical_path in logical_paths {
                let dest_path = target_dir.join(logical_path);
                if let Some(parent) = dest_path.parent() {
                    fs::create_dir_all(parent)?;
                }
                let mut reader = self.read_fs.open(&src_full_path)?;
                let mut writer = File::create(&dest_path)?;
                io::copy(&mut reader, &mut writer)?;
            }
        }

        Ok(())
    }

    /// Validates the entire object against the OCFL specification.
    pub fn validate(&self) -> Result<ValidationReport> {
        let mut report = ValidationReport::new();

        // 1. Namaste validation
        match Namaste::read_object(self.read_fs.as_ref(), &self.base_path) {
            Ok(v) => {
                if v != self.version {
                    report.add_error(
                        "E038",
                        format!("Object Namaste version {} does not match expected {}", v, self.version),
                        Some(self.base_path.clone()),
                    );
                }
            }
            Err(e) => {
                report.add_error("E003", format!("Object Namaste error: {}", e), Some(self.base_path.clone()));
            }
        }

        // 2. Inventory and Sidecar validation in root
        let inv_path = fs_util::join_path(&self.base_path, "inventory.json");
        if !fs_util::exists(self.read_fs.as_ref(), &inv_path) {
            report.add_error("E063", "Missing inventory.json in object root", Some(self.base_path.clone()));
            return Ok(report);
        }

        let inv_content = match fs_util::read_to_string(self.read_fs.as_ref(), &inv_path) {
            Ok(c) => c,
            Err(e) => {
                report.add_error("E033", format!("Cannot read inventory.json: {}", e), Some(inv_path));
                return Ok(report);
            }
        };

        let root_inventory = match Inventory::from_json(&inv_content) {
            Ok(i) => i,
            Err(e) => {
                report.add_error("E033", format!("Invalid JSON in inventory.json: {}", e), Some(inv_path));
                return Ok(report);
            }
        };

        let digest_algo = root_inventory.digest_algorithm;
        let sidecar_file = format!("inventory.json.{}", digest_algo.as_str());
        let sidecar_path = fs_util::join_path(&self.base_path, &sidecar_file);

        if !fs_util::exists(self.read_fs.as_ref(), &sidecar_path) {
            report.add_error("E058", format!("Missing inventory sidecar {}", sidecar_file), Some(self.base_path.clone()));
        } else if let Ok(sidecar_text) = fs_util::read_to_string(self.read_fs.as_ref(), &sidecar_path) {
            let expected_digest = sidecar_text.split_whitespace().next().unwrap_or("");
            let calc_digest = digest_algo.digest_bytes(inv_content.as_bytes());
            if !expected_digest.eq_ignore_ascii_case(&calc_digest) {
                report.add_error(
                    "E060",
                    format!("Root inventory digest mismatch (sidecar={}, calculated={})", expected_digest, calc_digest),
                    Some(inv_path),
                );
            }
        }

        // 3. Manifest file existence and digest check
        for (digest, files) in &root_inventory.manifest {
            for rel_file in files {
                let full_file = fs_util::join_path(&self.base_path, rel_file);
                if !fs_util::exists(self.read_fs.as_ref(), &full_file) {
                    report.add_error("E092", format!("Manifest file '{}' does not exist", rel_file), Some(full_file));
                } else if let Ok(reader) = self.read_fs.open(&full_file) {
                    if let Ok(actual_digest) = digest_algo.digest_reader(reader) {
                        if !actual_digest.eq_ignore_ascii_case(digest) {
                            report.add_error(
                                "E092",
                                format!("File digest mismatch for '{}': manifest={}, calculated={}", rel_file, digest, actual_digest),
                                Some(full_file),
                            );
                        }
                    }
                }
            }
        }

        // 4. Versions sequence and state references
        for (v_id, version) in &root_inventory.versions {
            for (digest, logical_paths) in &version.state {
                if !root_inventory.manifest.contains_key(digest) {
                    report.add_error(
                        "E050",
                        format!("Version {} state references digest {} not in manifest", v_id, digest),
                        Some(self.base_path.clone()),
                    );
                }
                for lpath in logical_paths {
                    if let Err(e) = validate_ocfl_path(lpath) {
                        report.add_error("E052", format!("Invalid logical path '{}' in version {}: {}", lpath, v_id, e), Some(self.base_path.clone()));
                    }
                }
            }
        }

        Ok(report)
    }
}

/// Source for a file being staged into a new version.
#[derive(Debug)]
pub enum StagedFileSource {
    Path(PathBuf),
    Bytes(Vec<u8>),
    InheritedDigest(String),
}

#[derive(Debug)]
enum StagedFilePayload {
    Path(PathBuf),
    Bytes(Vec<u8>),
    Inherited,
}

/// Builder for constructing a new OCFL version.
pub struct VersionBuilder {
    user: Option<User>,
    message: Option<String>,
    created: Option<String>,
    staged_files: HashMap<String, StagedFileSource>,
}

impl VersionBuilder {
    pub fn new(object: &OcflObject, user: Option<User>, message: Option<String>) -> Self {
        let mut staged_files = HashMap::new();

        // If there is a current HEAD, inherit existing files by default
        if let Some(head_version) = object.inventory().versions.get(&object.inventory().head) {
            for (digest, logical_paths) in &head_version.state {
                for path in logical_paths {
                    staged_files.insert(path.clone(), StagedFileSource::InheritedDigest(digest.clone()));
                }
            }
        }

        Self {
            user,
            message,
            created: None,
            staged_files,
        }
    }

    pub fn set_created(mut self, created: impl Into<String>) -> Self {
        self.created = Some(created.into());
        self
    }

    /// Adds or updates a file from a local filesystem path.
    pub fn add_file(mut self, logical_path: impl Into<String>, source_path: PathBuf) -> Self {
        self.staged_files.insert(
            normalize_ocfl_path(&logical_path.into()),
            StagedFileSource::Path(source_path),
        );
        self
    }

    /// Adds or updates a file from raw bytes.
    pub fn add_bytes(mut self, logical_path: impl Into<String>, bytes: Vec<u8>) -> Self {
        self.staged_files.insert(
            normalize_ocfl_path(&logical_path.into()),
            StagedFileSource::Bytes(bytes),
        );
        self
    }

    /// Recursively adds all files from a directory.
    pub fn add_directory(mut self, dir_path: &Path, prefix: Option<&str>) -> Result<Self> {
        for entry in WalkDir::new(dir_path) {
            let entry = entry.map_err(|e| OcflError::Io(io::Error::new(io::ErrorKind::Other, e)))?;
            if entry.file_type().is_file() {
                let rel = entry
                    .path()
                    .strip_prefix(dir_path)
                    .map_err(|e| OcflError::General(e.to_string()))?;
                let rel_str = rel.to_string_lossy().replace('\\', "/");
                let logical_path = if let Some(pfx) = prefix {
                    format!("{}/{}", pfx.trim_matches('/'), rel_str)
                } else {
                    rel_str
                };
                self = self.add_file(logical_path, entry.path().to_path_buf());
            }
        }
        Ok(self)
    }

    /// Removes a file from the new version state.
    pub fn remove_file(mut self, logical_path: &str) -> Self {
        let norm = normalize_ocfl_path(logical_path);
        self.staged_files.remove(&norm);
        self
    }

    /// Renames or moves a file within the new version state.
    pub fn rename_file(
        mut self,
        source_logical_path: &str,
        dest_logical_path: &str,
    ) -> Result<Self> {
        let norm_src = normalize_ocfl_path(source_logical_path);
        let norm_dest = normalize_ocfl_path(dest_logical_path);
        validate_ocfl_path(&norm_dest)?;

        if let Some(source) = self.staged_files.remove(&norm_src) {
            self.staged_files.insert(norm_dest, source);
            Ok(self)
        } else {
            Err(OcflError::General(format!(
                "Cannot rename: source file '{}' not found in staged version",
                source_logical_path
            )))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use filesystem_core::LocalFileSystem;
    use tempfile::tempdir;

    #[test]
    fn test_create_and_update_object() {
        let dir = tempdir().unwrap();
        let fs: Arc<dyn WritableFileSystem> = Arc::new(LocalFileSystem::new(dir.path()).unwrap());

        let mut obj = OcflObject::init(
            fs,
            "obj1",
            "test-object-1",
            OcflVersion::V1_1,
            DigestAlgorithm::Sha512,
            None,
        )
        .unwrap();

        // Version 1
        let v1 = obj
            .start_version(
                Some(User::new("Alice", Some("alice@test.org".to_string()))),
                Some("First commit".to_string()),
            )
            .add_bytes("file1.txt", b"Hello V1".to_vec())
            .add_bytes("docs/readme.md", b"# README".to_vec());

        let head = obj.commit_version(v1).unwrap();
        assert_eq!(head, "v1");

        // Validate
        let report = obj.validate().unwrap();
        assert!(report.is_valid(), "Report errors: {:?}", report.errors);

        // Version 2 (update file1, delete readme, add file2)
        let v2 = obj
            .start_version(
                Some(User::new("Bob", None)),
                Some("Second commit".to_string()),
            )
            .add_bytes("file1.txt", b"Hello V2 updated".to_vec())
            .add_bytes("file2.txt", b"Hello File 2".to_vec())
            .remove_file("docs/readme.md");

        let head2 = obj.commit_version(v2).unwrap();
        assert_eq!(head2, "v2");

        // Validate again
        let report2 = obj.validate().unwrap();
        assert!(report2.is_valid(), "Report errors: {:?}", report2.errors);

        // Extract v1 to check readme was preserved in v1
        let extract_v1 = dir.path().join("extract_v1");
        obj.extract(Some("v1"), &extract_v1).unwrap();
        assert!(extract_v1.join("file1.txt").exists());
        assert!(extract_v1.join("docs/readme.md").exists());
        assert_eq!(
            fs::read_to_string(extract_v1.join("file1.txt")).unwrap(),
            "Hello V1"
        );

        // Extract v2 to check updates
        let extract_v2 = dir.path().join("extract_v2");
        obj.extract(Some("v2"), &extract_v2).unwrap();
        assert!(extract_v2.join("file1.txt").exists());
        assert!(!extract_v2.join("docs/readme.md").exists());
        assert_eq!(
            fs::read_to_string(extract_v2.join("file1.txt")).unwrap(),
            "Hello V2 updated"
        );
    }
}
