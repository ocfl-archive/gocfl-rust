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
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::Result;

/// Base trait for all OCFL extensions.
pub trait Extension: Send + Sync {
    /// Returns the unique extension name (e.g. "0002-flat-direct-storage-layout").
    fn name(&self) -> &str;

    /// Returns a human-readable description of the extension.
    fn description(&self) -> &str;

    /// Serializes the current extension configuration to JSON.
    fn to_json(&self) -> Result<Value>;
}

/// Extension trait for storage root layouts.
pub trait StorageLayoutExtension: Extension {
    /// Computes the storage relative path for an object ID inside the OCFL storage root.
    fn build_storage_path(&self, object_id: &str) -> Result<String>;
}

/// Common base configuration present in all extension config.json files.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaseExtensionConfig {
    #[serde(rename = "extensionName")]
    pub extension_name: String,
}

/// Registry and loader for OCFL extensions.
#[derive(Clone, Default)]
pub struct ExtensionManager {
    layout_extensions: HashMap<String, Arc<dyn StorageLayoutExtension>>,
}

impl ExtensionManager {
    pub fn new() -> Self {
        Self {
            layout_extensions: HashMap::new(),
        }
    }

    /// Registers a storage layout extension.
    pub fn register_layout(&mut self, layout: Arc<dyn StorageLayoutExtension>) {
        self.layout_extensions.insert(layout.name().to_string(), layout);
    }

    /// Gets a registered layout extension by name.
    pub fn get_layout(&self, name: &str) -> Option<Arc<dyn StorageLayoutExtension>> {
        self.layout_extensions.get(name).cloned()
    }

    /// Lists all registered layout extension names.
    pub fn list_layouts(&self) -> Vec<String> {
        self.layout_extensions.keys().cloned().collect()
    }

    /// Writes an extension's configuration into `<dir>/extensions/<extension_name>/config.json`.
    pub fn write_extension_config(dir: &Path, ext: &dyn Extension) -> Result<PathBuf> {
        let ext_dir = dir.join("extensions").join(ext.name());
        fs::create_dir_all(&ext_dir)?;
        let config_path = ext_dir.join("config.json");
        let json_val = ext.to_json()?;
        let json_str = serde_json::to_string_pretty(&json_val)?;
        fs::write(&config_path, json_str)?;
        Ok(config_path)
    }

    /// Reads an extension's configuration from `<dir>/extensions/<extension_name>/config.json` if it exists.
    pub fn read_extension_config(dir: &Path, ext_name: &str) -> Result<Option<Value>> {
        let config_path = dir.join("extensions").join(ext_name).join("config.json");
        if config_path.exists() {
            let data = fs::read_to_string(&config_path)?;
            let val: Value = serde_json::from_str(&data)?;
            Ok(Some(val))
        } else {
            Ok(None)
        }
    }

    /// Scans `<dir>/extensions/` and returns list of extension names found.
    pub fn discover_extensions(dir: &Path) -> Result<Vec<String>> {
        let ext_dir = dir.join("extensions");
        if !ext_dir.exists() {
            return Ok(Vec::new());
        }
        let mut names = Vec::new();
        for entry in fs::read_dir(ext_dir)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                if let Some(name) = entry.file_name().to_str() {
                    names.push(name.to_string());
                }
            }
        }
        Ok(names)
    }
}
