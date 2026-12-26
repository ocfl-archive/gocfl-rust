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
use std::sync::Arc;

use filesystem_core::{ReadOnlyFileSystem, WritableFileSystem};
use gocfl_utils::DigestAlgorithm;

use crate::error::{OcflError, Result};
use crate::extension::{ExtensionManager, StorageLayoutExtension};
use crate::fs_util;
use crate::object::OcflObject;
use crate::spec::{Namaste, OcflVersion};
use crate::validation::ValidationReport;

/// An OCFL Storage Root managing repository layout, extensions, and object resolution.
#[derive(Clone)]
pub struct StorageRoot {
    read_fs: Arc<dyn ReadOnlyFileSystem>,
    write_fs: Option<Arc<dyn WritableFileSystem>>,
    base_path: String,
    version: OcflVersion,
    layout: Option<Arc<dyn StorageLayoutExtension>>,
    extension_manager: ExtensionManager,
}

impl StorageRoot {
    /// Initializes an OCFL Storage Root at `base_path` inside `write_fs` with optional storage layout.
    pub fn init(
        write_fs: Arc<dyn WritableFileSystem>,
        base_path: impl Into<String>,
        version: OcflVersion,
        layout: Option<Arc<dyn StorageLayoutExtension>>,
        mut extension_manager: ExtensionManager,
    ) -> Result<Self> {
        let base_path = fs_util::normalize_rel_path(&base_path.into());
        if fs_util::exists(write_fs.as_ref(), &base_path) {
            if !write_fs.is_empty(&base_path)? {
                return Err(OcflError::StorageRootAlreadyExists(base_path));
            }
        } else {
            write_fs.mkdir(&base_path)?;
        }

        // Write Namaste declaration
        Namaste::write_root(write_fs.as_ref(), &base_path, version)?;

        // Write layout extension configuration if present
        if let Some(ref l) = layout {
            extension_manager.register_layout(l.clone());
            ExtensionManager::write_extension_config(write_fs.as_ref(), &base_path, l.as_ref())?;

            // Also write ocfl_layout.json
            let ocfl_layout_path = fs_util::join_path(&base_path, "ocfl_layout.json");
            let layout_json = serde_json::json!({
                "extension": l.name(),
                "description": l.description()
            });
            fs_util::write_str(
                write_fs.as_ref(),
                &ocfl_layout_path,
                &serde_json::to_string_pretty(&layout_json)?,
            )?;
        }

        let read_fs = fs_util::as_read_fs(write_fs.clone());
        Ok(Self {
            read_fs,
            write_fs: Some(write_fs),
            base_path,
            version,
            layout,
            extension_manager,
        })
    }

    /// Loads an existing OCFL storage root from `read_fs` (with optional `write_fs` for mutations).
    pub fn load(
        read_fs: Arc<dyn ReadOnlyFileSystem>,
        write_fs: Option<Arc<dyn WritableFileSystem>>,
        base_path: impl Into<String>,
        extension_manager: ExtensionManager,
    ) -> Result<Self> {
        let base_path = fs_util::normalize_rel_path(&base_path.into());
        if !fs_util::exists(read_fs.as_ref(), &base_path) {
            return Err(OcflError::StorageRootNotFound(base_path));
        }

        let version = Namaste::read_root(read_fs.as_ref(), &base_path)?;

        // Detect layout extension from ocfl_layout.json or extensions/ directory
        let ocfl_layout_path = fs_util::join_path(&base_path, "ocfl_layout.json");
        let mut layout = None;

        if fs_util::exists(read_fs.as_ref(), &ocfl_layout_path) {
            let data = fs_util::read_to_string(read_fs.as_ref(), &ocfl_layout_path)?;
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&data) {
                if let Some(ext_name) = val.get("extension").and_then(|v| v.as_str()) {
                    layout = extension_manager.get_layout(ext_name);
                }
            }
        }

        if layout.is_none() {
            let extensions = ExtensionManager::discover_extensions(read_fs.as_ref(), &base_path)?;
            for ext_name in extensions {
                if let Some(l) = extension_manager.get_layout(&ext_name) {
                    layout = Some(l);
                    break;
                }
            }
        }

        Ok(Self {
            read_fs,
            write_fs,
            base_path,
            version,
            layout,
            extension_manager,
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

    pub fn layout(&self) -> Option<Arc<dyn StorageLayoutExtension>> {
        self.layout.clone()
    }

    pub fn extension_manager(&self) -> &ExtensionManager {
        &self.extension_manager
    }

    /// Computes the relative filesystem path for an object ID inside this storage root.
    pub fn get_object_path(&self, object_id: &str) -> Result<String> {
        let rel = if let Some(ref l) = self.layout {
            let rel_path = l.build_storage_path(object_id)?;
            fs_util::normalize_rel_path(&rel_path)
        } else {
            // Default to direct layout if no layout extension configured
            fs_util::normalize_rel_path(object_id)
        };
        Ok(fs_util::join_path(&self.base_path, &rel))
    }

    /// Creates and initializes a new OCFL object in this storage root.
    pub fn create_object(
        &self,
        object_id: &str,
        digest_algorithm: DigestAlgorithm,
        content_directory: Option<String>,
    ) -> Result<OcflObject> {
        let write_fs = self
            .write_fs
            .as_ref()
            .ok_or_else(|| OcflError::ReadOnly(self.base_path.clone()))?;
        let obj_path = self.get_object_path(object_id)?;
        OcflObject::init(
            write_fs.clone(),
            obj_path,
            object_id,
            self.version,
            digest_algorithm,
            content_directory,
        )
    }

    /// Opens an existing OCFL object in this storage root.
    pub fn open_object(&self, object_id: &str) -> Result<OcflObject> {
        let obj_path = self.get_object_path(object_id)?;
        OcflObject::load(self.read_fs.clone(), self.write_fs.clone(), obj_path)
    }

    /// Scans the storage root for all OCFL objects (by finding object Namaste files).
    pub fn list_objects(&self) -> Result<Vec<String>> {
        let mut objects = Vec::new();
        for file_path in fs_util::walk_files(self.read_fs.as_ref(), &self.base_path)? {
            let file_name = file_path.rsplit('/').next().unwrap_or(&file_path);
            if file_name.starts_with("0=ocfl_object_") {
                let parent = fs_util::parent_of(&file_path);
                if parent != self.base_path.trim_matches('/') {
                    objects.push(parent.to_string());
                }
            }
        }
        Ok(objects)
    }

    /// Validates the storage root and all contained objects.
    pub fn validate(&self) -> Result<ValidationReport> {
        let mut report = ValidationReport::new();

        // 1. Root Namaste check
        match Namaste::read_root(self.read_fs.as_ref(), &self.base_path) {
            Ok(v) => {
                if v != self.version {
                    report.add_error(
                        "E076",
                        format!("Storage root Namaste version {} does not match expected {}", v, self.version),
                        Some(self.base_path.clone()),
                    );
                }
            }
            Err(e) => {
                report.add_error("E069", format!("Root Namaste error: {}", e), Some(self.base_path.clone()));
            }
        }

        // 2. Validate all objects inside
        for obj_dir in self.list_objects()? {
            match OcflObject::load(self.read_fs.clone(), None, obj_dir.clone()) {
                Ok(obj) => {
                    let obj_report = obj.validate()?;
                    report.merge(obj_report);
                }
                Err(e) => {
                    report.add_error("E001", format!("Failed to load object at {}: {}", obj_dir, e), Some(obj_dir));
                }
            }
        }

        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use filesystem_core::LocalFileSystem;
    use tempfile::tempdir;

    #[test]
    fn test_storage_root_init_and_validate() {
        let dir = tempdir().unwrap();
        let fs: Arc<dyn WritableFileSystem> = Arc::new(LocalFileSystem::new(dir.path()).unwrap());

        let manager = ExtensionManager::new();
        let root = StorageRoot::init(fs, "ocfl_root", OcflVersion::V1_1, None, manager).unwrap();

        let report = root.validate().unwrap();
        assert!(report.is_valid(), "Errors: {:?}", report.errors);
    }
}
