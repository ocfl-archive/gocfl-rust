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
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gocfl_utils::DigestAlgorithm;
use walkdir::WalkDir;

use crate::error::{OcflError, Result};
use crate::extension::{ExtensionManager, StorageLayoutExtension};
use crate::object::OcflObject;
use crate::spec::{Namaste, OcflVersion};
use crate::validation::ValidationReport;

/// An OCFL Storage Root managing repository layout, extensions, and object resolution.
#[derive(Clone)]
pub struct StorageRoot {
    path: PathBuf,
    version: OcflVersion,
    layout: Option<Arc<dyn StorageLayoutExtension>>,
    extension_manager: ExtensionManager,
}

impl StorageRoot {
    /// Initializes an OCFL Storage Root at the given path with optional storage layout.
    pub fn init(
        path: PathBuf,
        version: OcflVersion,
        layout: Option<Arc<dyn StorageLayoutExtension>>,
        mut extension_manager: ExtensionManager,
    ) -> Result<Self> {
        if path.exists() {
            if fs::read_dir(&path)?.next().is_some() {
                return Err(OcflError::StorageRootAlreadyExists(path));
            }
        } else {
            fs::create_dir_all(&path)?;
        }

        // Write Namaste declaration
        Namaste::write_root(&path, version)?;

        // Write layout extension configuration if present
        if let Some(ref l) = layout {
            extension_manager.register_layout(l.clone());
            ExtensionManager::write_extension_config(&path, l.as_ref())?;

            // Also write ocfl_layout.json if spec v1.1
            let ocfl_layout_path = path.join("ocfl_layout.json");
            let layout_json = serde_json::json!({
                "extension": l.name(),
                "description": l.description()
            });
            fs::write(ocfl_layout_path, serde_json::to_string_pretty(&layout_json)?)?;
        }

        Ok(Self {
            path,
            version,
            layout,
            extension_manager,
        })
    }

    /// Loads an existing OCFL storage root from disk.
    pub fn load(path: PathBuf, extension_manager: ExtensionManager) -> Result<Self> {
        if !path.exists() {
            return Err(OcflError::StorageRootNotFound(path));
        }

        let version = Namaste::read_root(&path)?;

        // Detect layout extension from ocfl_layout.json or extensions/ directory
        let ocfl_layout_path = path.join("ocfl_layout.json");
        let mut layout = None;

        if ocfl_layout_path.exists() {
            let data = fs::read_to_string(&ocfl_layout_path)?;
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&data) {
                if let Some(ext_name) = val.get("extension").and_then(|v| v.as_str()) {
                    layout = extension_manager.get_layout(ext_name);
                }
            }
        }

        if layout.is_none() {
            let extensions = ExtensionManager::discover_extensions(&path)?;
            for ext_name in extensions {
                if let Some(l) = extension_manager.get_layout(&ext_name) {
                    layout = Some(l);
                    break;
                }
            }
        }

        Ok(Self {
            path,
            version,
            layout,
            extension_manager,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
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

    /// Computes the filesystem path for an object ID inside this storage root.
    pub fn get_object_path(&self, object_id: &str) -> Result<PathBuf> {
        if let Some(ref l) = self.layout {
            let rel_path = l.build_storage_path(object_id)?;
            let rel_path_clean = rel_path.trim_matches('/').replace('\\', "/");
            Ok(self.path.join(rel_path_clean))
        } else {
            // Default to direct layout if no layout extension configured
            Ok(self.path.join(object_id))
        }
    }

    /// Creates and initializes a new OCFL object in this storage root.
    pub fn create_object(
        &self,
        object_id: &str,
        digest_algorithm: DigestAlgorithm,
        content_directory: Option<String>,
    ) -> Result<OcflObject> {
        let obj_path = self.get_object_path(object_id)?;
        OcflObject::init(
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
        OcflObject::load(obj_path)
    }

    /// Scans the storage root for all OCFL objects (by finding object Namaste files).
    pub fn list_objects(&self) -> Result<Vec<PathBuf>> {
        let mut objects = Vec::new();
        for entry in WalkDir::new(&self.path).min_depth(1) {
            let entry = entry.map_err(|e| OcflError::Io(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
            if entry.file_type().is_file() {
                let file_name = entry.file_name().to_string_lossy();
                if file_name.starts_with("0=ocfl_object_") {
                    if let Some(parent) = entry.path().parent() {
                        objects.push(parent.to_path_buf());
                    }
                }
            }
        }
        Ok(objects)
    }

    /// Validates the storage root and all contained objects.
    pub fn validate(&self) -> Result<ValidationReport> {
        let mut report = ValidationReport::new();

        // 1. Root Namaste check
        match Namaste::read_root(&self.path) {
            Ok(v) => {
                if v != self.version {
                    report.add_error(
                        "E076",
                        format!("Storage root Namaste version {} does not match expected {}", v, self.version),
                        Some(self.path.display().to_string()),
                    );
                }
            }
            Err(e) => {
                report.add_error("E069", format!("Root Namaste error: {}", e), Some(self.path.display().to_string()));
            }
        }

        // 2. Validate all objects inside
        for obj_dir in self.list_objects()? {
            match OcflObject::load(obj_dir.clone()) {
                Ok(obj) => {
                    let obj_report = obj.validate()?;
                    report.merge(obj_report);
                }
                Err(e) => {
                    report.add_error("E001", format!("Failed to load object at {}: {}", obj_dir.display(), e), Some(obj_dir.display().to_string()));
                }
            }
        }

        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_storage_root_init_and_validate() {
        let dir = tempdir().unwrap();
        let root_dir = dir.path().join("ocfl_root");

        let manager = ExtensionManager::new();
        let root = StorageRoot::init(root_dir, OcflVersion::V1_1, None, manager).unwrap();

        let report = root.validate().unwrap();
        assert!(report.is_valid(), "Errors: {:?}", report.errors);
    }
}
