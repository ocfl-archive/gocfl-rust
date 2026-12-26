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
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;
use std::sync::Arc;

use filesystem_core::{ReadOnlyFileSystem, WritableFileSystem};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{OcflError, Result};
use crate::fs_util;
use crate::spec::OcflVersion;
use crate::validation::{get_validation_error, ErrorCode, ValidationError};

/// Default extension name for the initial pointer extension.
pub const DEFAULT_EXTENSION_INITIAL_NAME: &str = "initial";
/// Default extension name for the gocfl extension manager.
pub const DEFAULT_EXTENSION_MANAGER_NAME: &str = "NNNN-gocfl-extension-manager";

/// Scope where an OCFL extension applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExtensionScope {
    StorageRoot,
    Object,
}

impl ExtensionScope {
    pub fn as_str(&self) -> &'static str {
        match self {
            ExtensionScope::StorageRoot => "storageroot",
            ExtensionScope::Object => "object",
        }
    }
}

impl fmt::Display for ExtensionScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Severity of a diagnostic notice emitted during autoconfiguration or initconfig.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NoticeLevel {
    Info,
    Warning,
    Error,
}

impl NoticeLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            NoticeLevel::Info => "info",
            NoticeLevel::Warning => "warning",
            NoticeLevel::Error => "error",
        }
    }
}

impl fmt::Display for NoticeLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Structured diagnostic hint returned by autoconfiguration or config initialization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigNotice {
    pub level: NoticeLevel,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub component: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub hint: String,
}

impl fmt::Display for ConfigNotice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: ", self.level)?;
        if !self.component.is_empty() {
            write!(f, "[{}] ", self.component)?;
        }
        f.write_str(&self.message)?;
        if !self.hint.is_empty() {
            write!(f, " ({})", self.hint)?;
        }
        Ok(())
    }
}

/// Result of running `init_config` or `autoconfig` on an extension.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoconfigResult {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub values: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notices: Vec<ConfigNotice>,
}

impl AutoconfigResult {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_notice(
        &mut self,
        level: NoticeLevel,
        component: impl Into<String>,
        message: impl Into<String>,
        hint: impl Into<String>,
    ) {
        self.notices.push(ConfigNotice {
            level,
            component: component.into(),
            message: message.into(),
            hint: hint.into(),
        });
    }

    pub fn add_info(
        &mut self,
        component: impl Into<String>,
        message: impl Into<String>,
        hint: impl Into<String>,
    ) {
        self.add_notice(NoticeLevel::Info, component, message, hint);
    }

    pub fn add_warning(
        &mut self,
        component: impl Into<String>,
        message: impl Into<String>,
        hint: impl Into<String>,
    ) {
        self.add_notice(NoticeLevel::Warning, component, message, hint);
    }

    pub fn add_error(
        &mut self,
        component: impl Into<String>,
        message: impl Into<String>,
        hint: impl Into<String>,
    ) {
        self.add_notice(NoticeLevel::Error, component, message, hint);
    }

    /// Returns `true` if any notice has level `Warning` or `Error`.
    pub fn has_warnings(&self) -> bool {
        self.notices
            .iter()
            .any(|n| matches!(n.level, NoticeLevel::Warning | NoticeLevel::Error))
    }

    /// Merges another `AutoconfigResult` into this one.
    pub fn merge(&mut self, other: AutoconfigResult) {
        self.values.extend(other.values);
        self.notices.extend(other.notices);
    }
}

/// Embedded default configuration file for an OCFL extension (e.g. `config.json` or a schema file).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefaultExtensionFile {
    pub scope: ExtensionScope,
    pub extension_name: String,
    pub relative_path: String,
    pub content: Vec<u8>,
}

impl DefaultExtensionFile {
    pub fn new(
        scope: ExtensionScope,
        extension_name: impl Into<String>,
        relative_path: impl Into<String>,
        content: impl Into<Vec<u8>>,
    ) -> Self {
        Self {
            scope,
            extension_name: extension_name.into(),
            relative_path: relative_path.into(),
            content: content.into(),
        }
    }

    pub fn json_config(
        scope: ExtensionScope,
        extension_name: impl Into<String>,
        value: &Value,
    ) -> Result<Self> {
        let mut content = serde_json::to_string_pretty(value)?;
        content.push('\n');
        Ok(Self::new(
            scope,
            extension_name,
            "config.json",
            content.into_bytes(),
        ))
    }
}

/// Base trait for all OCFL extensions.
pub trait Extension: Send + Sync {
    /// Returns the unique extension name (e.g. "0002-flat-direct-storage-layout").
    fn name(&self) -> &str;

    /// Returns a human-readable description of the extension.
    fn description(&self) -> &str;

    /// Serializes the current extension configuration to JSON.
    fn to_json(&self) -> Result<Value>;

    /// Optional capability: provides embedded default OCFL extension config files.
    fn as_default_config_provider(&self) -> Option<&dyn DefaultConfigProvider> {
        None
    }

    /// Optional capability: initializes runtime config and extracts helper scripts.
    fn as_initializable_config(&self) -> Option<&dyn InitializableConfig> {
        None
    }

    /// Optional capability: probes the runtime environment without writing files.
    fn as_autoconfigurable(&self) -> Option<&dyn Autoconfigurable> {
        None
    }
}

/// Optional trait for extensions providing embedded default OCFL `config.json` files
/// (and optional supporting files such as JSON schemas).
pub trait DefaultConfigProvider: Extension {
    fn default_configs(&self) -> Result<Vec<DefaultExtensionFile>>;
}

/// Optional trait for extensions that support environment initialization (e.g. extracting helper scripts).
pub trait InitializableConfig: Extension {
    fn init_config(&self, script_folder: &str) -> Result<AutoconfigResult>;
}

/// Optional trait for extensions that support dynamic runtime environment probing without writing files.
pub trait Autoconfigurable: Extension {
    fn autoconfig(&self) -> Result<AutoconfigResult>;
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

/// A registered extension entry paired with its scope and canonical name.
#[derive(Clone)]
pub struct RegisteredExtension {
    pub scope: ExtensionScope,
    pub name: String,
    pub extension: Arc<dyn Extension>,
}

/// Result of reading an extension `config.json` with optional directory-name fallback.
#[derive(Debug, Clone)]
pub struct LoadedExtensionConfig {
    pub value: Value,
    pub extension_name: String,
    pub inferred_name: bool,
    pub validation_error: Option<ValidationError>,
}

/// Built-in `initial` extension pointing to `NNNN-gocfl-extension-manager`.
#[derive(Debug, Clone)]
pub struct InitialExtension {
    pub extension: String,
}

impl Default for InitialExtension {
    fn default() -> Self {
        Self {
            extension: DEFAULT_EXTENSION_MANAGER_NAME.to_string(),
        }
    }
}

impl Extension for InitialExtension {
    fn name(&self) -> &str {
        DEFAULT_EXTENSION_INITIAL_NAME
    }

    fn description(&self) -> &str {
        "Initial extension pointing to the active OCFL extension manager"
    }

    fn to_json(&self) -> Result<Value> {
        Ok(serde_json::json!({
            "extensionName": DEFAULT_EXTENSION_INITIAL_NAME,
            "extension": self.extension,
        }))
    }

    fn as_default_config_provider(&self) -> Option<&dyn DefaultConfigProvider> {
        Some(self)
    }
}

impl DefaultConfigProvider for InitialExtension {
    fn default_configs(&self) -> Result<Vec<DefaultExtensionFile>> {
        let json = self.to_json()?;
        Ok(vec![
            DefaultExtensionFile::json_config(
                ExtensionScope::StorageRoot,
                DEFAULT_EXTENSION_INITIAL_NAME,
                &json,
            )?,
            DefaultExtensionFile::json_config(
                ExtensionScope::Object,
                DEFAULT_EXTENSION_INITIAL_NAME,
                &json,
            )?,
        ])
    }
}

/// Built-in `NNNN-gocfl-extension-manager` extension defining default sort and exclusion rules.
#[derive(Debug, Clone, Default)]
pub struct GocflExtensionManagerExtension;

impl GocflExtensionManagerExtension {
    pub fn default_storageroot_json() -> Value {
        serde_json::json!({
            "extensionName": DEFAULT_EXTENSION_MANAGER_NAME,
            "sort": {
                "StorageRootPath": [
                    "NNNN-direct-clean-path-layout"
                ]
            },
            "exclusion": {
                "StorageRootPath": [
                    [
                        "NNNN-direct-clean-path-layout",
                        "0011-direct-clean-path-layout",
                        "0003-hash-and-id-n-tuple-storage-layout",
                        "0004-hashed-n-tuple-storage-layout",
                        "0002-flat-direct-storage-layout",
                        "0006-flat-omit-prefix-storage-layout",
                        "0007-n-tuple-omit-prefix-storage-layout",
                        "0010-differential-n-tuple-omit-prefix-storage-layout",
                        "0012-hash-and-no-prefix-id-n-tuple-storage-layout",
                        "NNNN-pairtree-storage-layout",
                        "NNNN-direct-path-layout",
                        "NNNN-uri-direct-storage-layout"
                    ]
                ]
            }
        })
    }

    pub fn default_object_json() -> Value {
        serde_json::json!({
            "extensionName": DEFAULT_EXTENSION_MANAGER_NAME,
            "sort": {
                "ObjectContentPath": [
                    "NNNN-direct-clean-path-layout",
                    "NNNN-content-subpath"
                ],
                "ObjectChange": [
                    "NNNN-indexer",
                    "NNNN-metafile"
                ]
            },
            "exclusion": {
                "ObjectContentPath": [
                    [
                        "NNNN-direct-clean-path-layout",
                        "NNNN-direct-path-layout"
                    ]
                ]
            }
        })
    }
}

impl Extension for GocflExtensionManagerExtension {
    fn name(&self) -> &str {
        DEFAULT_EXTENSION_MANAGER_NAME
    }

    fn description(&self) -> &str {
        "GOCFL extension manager defining default sorting and mutual exclusion rules"
    }

    fn to_json(&self) -> Result<Value> {
        Ok(Self::default_storageroot_json())
    }

    fn as_default_config_provider(&self) -> Option<&dyn DefaultConfigProvider> {
        Some(self)
    }
}

impl DefaultConfigProvider for GocflExtensionManagerExtension {
    fn default_configs(&self) -> Result<Vec<DefaultExtensionFile>> {
        Ok(vec![
            DefaultExtensionFile::json_config(
                ExtensionScope::StorageRoot,
                DEFAULT_EXTENSION_MANAGER_NAME,
                &Self::default_storageroot_json(),
            )?,
            DefaultExtensionFile::json_config(
                ExtensionScope::Object,
                DEFAULT_EXTENSION_MANAGER_NAME,
                &Self::default_object_json(),
            )?,
        ])
    }
}

/// Registry and loader for OCFL extensions.
#[derive(Clone, Default)]
pub struct ExtensionManager {
    layout_extensions: HashMap<String, Arc<dyn StorageLayoutExtension>>,
    extensions: BTreeMap<(ExtensionScope, String), Arc<dyn Extension>>,
}

impl ExtensionManager {
    pub fn new() -> Self {
        Self {
            layout_extensions: HashMap::new(),
            extensions: BTreeMap::new(),
        }
    }

    /// Registers the built-in `initial` and `NNNN-gocfl-extension-manager` extensions.
    pub fn register_builtins(&mut self) {
        let initial: Arc<dyn Extension> = Arc::new(InitialExtension::default());
        self.register_extension(ExtensionScope::StorageRoot, initial.clone());
        self.register_extension(ExtensionScope::Object, initial);

        let manager_ext: Arc<dyn Extension> = Arc::new(GocflExtensionManagerExtension);
        self.register_extension(ExtensionScope::StorageRoot, manager_ext.clone());
        self.register_extension(ExtensionScope::Object, manager_ext);
    }

    /// Registers a general OCFL extension for a given scope.
    pub fn register_extension(&mut self, scope: ExtensionScope, ext: Arc<dyn Extension>) {
        self.extensions.insert((scope, ext.name().to_string()), ext);
    }

    /// Registers a storage layout extension (also registered under `ExtensionScope::StorageRoot`).
    pub fn register_layout(&mut self, layout: Arc<dyn StorageLayoutExtension>) {
        let name = layout.name().to_string();
        self.layout_extensions.insert(name.clone(), layout.clone());
        self.extensions.insert((ExtensionScope::StorageRoot, name), layout);
    }

    /// Gets a registered layout extension by name.
    pub fn get_layout(&self, name: &str) -> Option<Arc<dyn StorageLayoutExtension>> {
        self.layout_extensions.get(name).cloned()
    }

    /// Gets a registered extension by scope and name.
    pub fn get_extension(&self, scope: ExtensionScope, name: &str) -> Option<Arc<dyn Extension>> {
        self.extensions.get(&(scope, name.to_string())).cloned()
    }

    /// Lists all registered layout extension names.
    pub fn list_layouts(&self) -> Vec<String> {
        let mut names: Vec<String> = self.layout_extensions.keys().cloned().collect();
        names.sort();
        names
    }

    /// Returns all registered extensions in deterministic sorted order `(scope, name)`.
    pub fn registered_extensions(&self) -> Vec<RegisteredExtension> {
        self.extensions
            .iter()
            .map(|((scope, name), extension)| RegisteredExtension {
                scope: *scope,
                name: name.clone(),
                extension: extension.clone(),
            })
            .collect()
    }

    /// Returns unique registered extensions deduplicated by extension name (sorted by `(scope, name)`).
    pub fn registered_unique_extensions(&self) -> Vec<RegisteredExtension> {
        let mut seen = BTreeSet::new();
        let mut result = Vec::new();
        for entry in self.registered_extensions() {
            if seen.insert(entry.name.clone()) {
                result.push(entry);
            }
        }
        result
    }

    /// Writes all default extension configuration files from registered `DefaultConfigProvider`s
    /// into `<target_dir>/<scope>/<extension_name>/<relative_path>`.
    pub fn write_default_configs(
        &self,
        fs: &dyn WritableFileSystem,
        target_dir: &str,
    ) -> Result<Vec<String>> {
        let all = ["*".to_string()];
        let (written, _warnings) =
            self.write_default_configs_selected(fs, target_dir, &all, &all)?;
        Ok(written)
    }

    /// Writes selected default extension configuration files for `storageroot` and `object` scopes
    /// into `<target_dir>/<scope>/<extension_name>/<relative_path>`.
    ///
    /// Passing `"*"` in a selection slice includes all registered extensions providing defaults
    /// for that scope. Returns `(written_paths, warning_messages)`.
    pub fn write_default_configs_selected(
        &self,
        fs: &dyn WritableFileSystem,
        target_dir: &str,
        storageroot_selected: &[String],
        object_selected: &[String],
    ) -> Result<(Vec<String>, Vec<String>)> {
        let parse_selection = |selected: &[String]| -> (bool, BTreeSet<String>) {
            let mut want = BTreeSet::new();
            for raw in selected {
                let name = raw.trim();
                if name.is_empty() {
                    continue;
                }
                if name == "*" {
                    return (true, BTreeSet::new());
                }
                want.insert(name.to_string());
            }
            (false, want)
        };

        let (sr_all, sr_want) = parse_selection(storageroot_selected);
        let (obj_all, obj_want) = parse_selection(object_selected);

        let mut sr_found = BTreeSet::new();
        let mut obj_found = BTreeSet::new();
        let mut written = Vec::new();
        let mut warnings = Vec::new();

        for entry in self.registered_unique_extensions() {
            if let Some(provider) = entry.extension.as_default_config_provider() {
                for file in provider.default_configs()? {
                    let (include_all, want, found) = match file.scope {
                        ExtensionScope::StorageRoot => (sr_all, &sr_want, &mut sr_found),
                        ExtensionScope::Object => (obj_all, &obj_want, &mut obj_found),
                    };

                    if !include_all && !want.contains(&file.extension_name) {
                        continue;
                    }
                    found.insert(file.extension_name.clone());

                    let scope_dir = fs_util::join_path(target_dir, file.scope.as_str());
                    let ext_dir = fs_util::join_path(&scope_dir, &file.extension_name);
                    let full_path = fs_util::join_path(&ext_dir, &file.relative_path);
                    let parent = fs_util::parent_of(&full_path);
                    if !parent.is_empty() {
                        fs.mkdir(parent)?;
                    }
                    fs.write_file(&full_path, &file.content)?;
                    written.push(full_path);
                }
            }
        }

        if !sr_all {
            for name in sr_want.difference(&sr_found) {
                warnings.push(format!(
                    "requested storageroot default extension '{}' not found among registered extensions",
                    name
                ));
            }
        }
        if !obj_all {
            for name in obj_want.difference(&obj_found) {
                warnings.push(format!(
                    "requested object default extension '{}' not found among registered extensions",
                    name
                ));
            }
        }

        Ok((written, warnings))
    }

    /// Runs `init_config` (when `script_folder` is `Some`) or falls back to `autoconfig`
    /// across all unique registered extensions, merging results and diagnostic notices.
    pub fn run_config_hooks(&self, script_folder: Option<&str>) -> Result<AutoconfigResult> {
        let mut combined = AutoconfigResult::new();
        for entry in self.registered_unique_extensions() {
            let res = if let Some(folder) = script_folder {
                if let Some(init) = entry.extension.as_initializable_config() {
                    Some(init.init_config(folder)?)
                } else if let Some(auto) = entry.extension.as_autoconfigurable() {
                    Some(auto.autoconfig()?)
                } else {
                    None
                }
            } else if let Some(auto) = entry.extension.as_autoconfigurable() {
                Some(auto.autoconfig()?)
            } else {
                None
            };

            if let Some(r) = res {
                combined.merge(r);
            }
        }
        Ok(combined)
    }

    /// Writes an extension's configuration into `<dir>/extensions/<extension_name>/config.json`.
    pub fn write_extension_config(
        fs: &dyn WritableFileSystem,
        dir: &str,
        ext: &dyn Extension,
    ) -> Result<String> {
        let ext_dir = fs_util::join_path(&fs_util::join_path(dir, "extensions"), ext.name());
        fs.mkdir(&ext_dir)?;
        let config_path = fs_util::join_path(&ext_dir, "config.json");
        let json_val = ext.to_json()?;
        let json_str = serde_json::to_string_pretty(&json_val)?;
        fs_util::write_str(fs, &config_path, &json_str)?;
        Ok(config_path)
    }

    /// Reads an extension's configuration from `<dir>/extensions/<extension_name>/config.json` if it exists.
    pub fn read_extension_config(
        fs: &dyn ReadOnlyFileSystem,
        dir: &str,
        ext_name: &str,
    ) -> Result<Option<Value>> {
        let ext_dir = fs_util::join_path(&fs_util::join_path(dir, "extensions"), ext_name);
        let config_path = fs_util::join_path(&ext_dir, "config.json");
        if fs_util::exists(fs, &config_path) {
            let data = fs_util::read_to_string(fs, &config_path)?;
            let val: Value = serde_json::from_str(&data)?;
            Ok(Some(val))
        } else {
            Ok(None)
        }
    }

    /// Reads an extension's configuration and infers `extensionName` from the directory name when
    /// omitted in non-strict mode (emitting an `E068` validation error mapped to `E000` for OCFL 1.1).
    pub fn read_extension_config_with_fallback(
        fs: &dyn ReadOnlyFileSystem,
        dir: &str,
        ext_dir_name: &str,
        version: OcflVersion,
        strict: bool,
    ) -> Result<Option<LoadedExtensionConfig>> {
        let Some(value) = Self::read_extension_config(fs, dir, ext_dir_name)? else {
            return Ok(None);
        };

        let obj = value.as_object().ok_or_else(|| {
            OcflError::ExtensionError(format!(
                "extension config for '{}' must be a JSON object",
                ext_dir_name
            ))
        })?;

        match obj.get("extensionName") {
            Some(Value::String(name)) => {
                let extension_name = name.clone();
                Ok(Some(LoadedExtensionConfig {
                    value,
                    extension_name,
                    inferred_name: false,
                    validation_error: None,
                }))
            }
            Some(_) => Err(OcflError::ExtensionError(format!(
                "field 'extensionName' in '{}' is not a string",
                ext_dir_name
            ))),
            None => {
                if strict || ext_dir_name.is_empty() {
                    return Err(OcflError::ExtensionError(format!(
                        "missing required field 'extensionName' in '{}'",
                        ext_dir_name
                    )));
                }
                let err = get_validation_error(version, ErrorCode::E068)
                    .with_context(format!("extensions/{}/config.json", ext_dir_name))
                    .with_description2(format!(
                        "extension config in '{}' is missing required property 'extensionName'",
                        ext_dir_name
                    ));
                Ok(Some(LoadedExtensionConfig {
                    value,
                    extension_name: ext_dir_name.to_string(),
                    inferred_name: true,
                    validation_error: Some(err),
                }))
            }
        }
    }

    /// Scans `<dir>/extensions/` and returns list of extension names found.
    /// Treats a missing `extensions/` directory as optional (returns empty list)
    /// while propagating other filesystem errors.
    pub fn discover_extensions(fs: &dyn ReadOnlyFileSystem, dir: &str) -> Result<Vec<String>> {
        let ext_dir = fs_util::join_path(dir, "extensions");
        match fs.read_dir(&ext_dir) {
            Ok(entries) => {
                let mut names = Vec::new();
                for entry in entries {
                    if entry.is_dir() {
                        names.push(entry.name);
                    }
                }
                names.sort();
                Ok(names)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(e) => Err(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use filesystem_core::LocalFileSystem;
    use tempfile::tempdir;

    struct DummyHookExtension {
        name: &'static str,
    }

    impl Extension for DummyHookExtension {
        fn name(&self) -> &str {
            self.name
        }

        fn description(&self) -> &str {
            "Dummy extension for initconfig/autoconfig tests"
        }

        fn to_json(&self) -> Result<Value> {
            Ok(serde_json::json!({ "extensionName": self.name }))
        }

        fn as_initializable_config(&self) -> Option<&dyn InitializableConfig> {
            Some(self)
        }

        fn as_autoconfigurable(&self) -> Option<&dyn Autoconfigurable> {
            Some(self)
        }
    }

    impl InitializableConfig for DummyHookExtension {
        fn init_config(&self, script_folder: &str) -> Result<AutoconfigResult> {
            let mut res = AutoconfigResult::new();
            res.values
                .insert(format!("{}.scripts", self.name), script_folder.to_string());
            res.add_info("init", "scripts prepared", script_folder);
            Ok(res)
        }
    }

    impl Autoconfigurable for DummyHookExtension {
        fn autoconfig(&self) -> Result<AutoconfigResult> {
            let mut res = AutoconfigResult::new();
            res.values
                .insert(format!("{}.enabled", self.name), "false".to_string());
            res.add_warning("probe", "optional tool not found", "tool-x");
            Ok(res)
        }
    }

    struct DummyAutoOnlyExtension;

    impl Extension for DummyAutoOnlyExtension {
        fn name(&self) -> &str {
            "NNNN-auto-only"
        }

        fn description(&self) -> &str {
            "Auto-only extension"
        }

        fn to_json(&self) -> Result<Value> {
            Ok(serde_json::json!({ "extensionName": "NNNN-auto-only" }))
        }

        fn as_autoconfigurable(&self) -> Option<&dyn Autoconfigurable> {
            Some(self)
        }
    }

    impl Autoconfigurable for DummyAutoOnlyExtension {
        fn autoconfig(&self) -> Result<AutoconfigResult> {
            let mut res = AutoconfigResult::new();
            res.values
                .insert("auto.mode".to_string(), "fallback".to_string());
            res.add_error("tika", "service unreachable", "http://localhost:9998");
            Ok(res)
        }
    }

    #[test]
    fn test_config_notice_display_and_has_warnings() {
        let mut res = AutoconfigResult::new();
        assert!(!res.has_warnings());

        res.add_info("siegfried", "using default signature", "");
        assert!(!res.has_warnings());
        assert_eq!(
            res.notices[0].to_string(),
            "info: [siegfried] using default signature"
        );

        res.add_warning("ffmpeg", "binary not found", "ffprobe");
        assert!(res.has_warnings());
        assert_eq!(
            res.notices[1].to_string(),
            "warning: [ffmpeg] binary not found (ffprobe)"
        );

        let mut other = AutoconfigResult::new();
        other.add_error("tika", "unreachable", "http://localhost:9998");
        other.values.insert("tika.enabled".into(), "false".into());
        res.merge(other);

        assert_eq!(res.notices.len(), 3);
        assert_eq!(res.values.get("tika.enabled").map(String::as_str), Some("false"));
    }

    #[test]
    fn test_register_builtins_and_write_default_configs() {
        let dir = tempdir().unwrap();
        let fs = LocalFileSystem::new(dir.path()).unwrap();

        let mut manager = ExtensionManager::new();
        manager.register_builtins();

        // Registered for both StorageRoot and Object (4 entries), 2 unique names.
        assert_eq!(manager.registered_extensions().len(), 4);
        let unique = manager.registered_unique_extensions();
        assert_eq!(unique.len(), 2);
        assert_eq!(unique[0].name, DEFAULT_EXTENSION_MANAGER_NAME);
        assert_eq!(unique[1].name, DEFAULT_EXTENSION_INITIAL_NAME);

        let written = manager.write_default_configs(&fs, "ext-defaults").unwrap();
        assert_eq!(written.len(), 4);

        let sr_initial: Value = serde_json::from_str(
            &fs_util::read_to_string(&fs, "ext-defaults/storageroot/initial/config.json").unwrap(),
        )
        .unwrap();
        assert_eq!(sr_initial["extensionName"], "initial");
        assert_eq!(sr_initial["extension"], DEFAULT_EXTENSION_MANAGER_NAME);

        let obj_mgr: Value = serde_json::from_str(
            &fs_util::read_to_string(
                &fs,
                "ext-defaults/object/NNNN-gocfl-extension-manager/config.json",
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(obj_mgr["extensionName"], DEFAULT_EXTENSION_MANAGER_NAME);
        assert!(obj_mgr["sort"]["ObjectContentPath"].is_array());
    }

    #[test]
    fn test_run_config_hooks_init_and_autoconfig_fallback() {
        let mut manager = ExtensionManager::new();
        manager.register_extension(
            ExtensionScope::Object,
            Arc::new(DummyHookExtension {
                name: "NNNN-hooked",
            }),
        );
        manager.register_extension(ExtensionScope::Object, Arc::new(DummyAutoOnlyExtension));

        // With script folder: init_config runs for DummyHookExtension, autoconfig fallback for DummyAutoOnlyExtension.
        let init_res = manager.run_config_hooks(Some("scripts")).unwrap();
        assert_eq!(
            init_res.values.get("NNNN-hooked.scripts").map(String::as_str),
            Some("scripts")
        );
        assert_eq!(
            init_res.values.get("auto.mode").map(String::as_str),
            Some("fallback")
        );
        assert!(init_res.has_warnings());

        // Without script folder: autoconfig runs for both.
        let auto_res = manager.run_config_hooks(None).unwrap();
        assert_eq!(
            auto_res.values.get("NNNN-hooked.enabled").map(String::as_str),
            Some("false")
        );
        assert_eq!(
            auto_res.values.get("auto.mode").map(String::as_str),
            Some("fallback")
        );
        assert!(auto_res.has_warnings());
    }

    #[test]
    fn test_read_extension_config_with_fallback() {
        let dir = tempdir().unwrap();
        let fs = LocalFileSystem::new(dir.path()).unwrap();

        fs.mkdir("extensions/0002-flat-direct-storage-layout").unwrap();
        fs_util::write_str(
            &fs,
            "extensions/0002-flat-direct-storage-layout/config.json",
            r#"{}"#,
        )
        .unwrap();

        // Missing extensions dir is optional.
        assert!(ExtensionManager::discover_extensions(&fs, "does-not-exist")
            .unwrap()
            .is_empty());

        // Strict mode fails when extensionName is omitted.
        assert!(ExtensionManager::read_extension_config_with_fallback(
            &fs,
            "",
            "0002-flat-direct-storage-layout",
            OcflVersion::V1_1,
            true,
        )
        .is_err());

        // Non-strict mode on OCFL 1.0 infers name and emits E068.
        let loaded_10 = ExtensionManager::read_extension_config_with_fallback(
            &fs,
            "",
            "0002-flat-direct-storage-layout",
            OcflVersion::V1_0,
            false,
        )
        .unwrap()
        .unwrap();
        assert!(loaded_10.inferred_name);
        assert_eq!(loaded_10.extension_name, "0002-flat-direct-storage-layout");
        assert_eq!(loaded_10.validation_error.unwrap().code, ErrorCode::E068);

        // Non-strict mode on OCFL 1.1 infers name and maps E068 -> E000.
        let loaded_11 = ExtensionManager::read_extension_config_with_fallback(
            &fs,
            "",
            "0002-flat-direct-storage-layout",
            OcflVersion::V1_1,
            false,
        )
        .unwrap()
        .unwrap();
        assert!(loaded_11.inferred_name);
        assert_eq!(loaded_11.validation_error.unwrap().code, ErrorCode::E000);
    }
}
