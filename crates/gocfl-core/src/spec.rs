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
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use filesystem_core::{ReadOnlyFileSystem, WritableFileSystem};
use gocfl_utils::DigestAlgorithm;
use serde::{Deserialize, Serialize};

use crate::error::{OcflError, Result};
use crate::fs_util;

/// OCFL specification version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum OcflVersion {
    #[serde(rename = "1.0")]
    V1_0,
    #[serde(rename = "1.1")]
    V1_1,
}

impl OcflVersion {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::V1_0 => "1.0",
            Self::V1_1 => "1.1",
        }
    }

    pub fn inventory_type_uri(&self) -> &'static str {
        match self {
            Self::V1_0 => "https://ocfl.io/1.0/spec/#inventory",
            Self::V1_1 => "https://ocfl.io/1.1/spec/#inventory",
        }
    }

    pub fn root_namaste_filename(&self) -> String {
        format!("0=ocfl_{}", self.as_str())
    }

    pub fn root_namaste_content(&self) -> String {
        format!("ocfl_{}\n", self.as_str())
    }

    pub fn object_namaste_filename(&self) -> String {
        format!("0=ocfl_object_{}", self.as_str())
    }

    pub fn object_namaste_content(&self) -> String {
        format!("ocfl_object_{}\n", self.as_str())
    }
}

impl fmt::Display for OcflVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl FromStr for OcflVersion {
    type Err = OcflError;

    fn from_str(s: &str) -> Result<Self> {
        match s {
            "1.0" | "1" | "v1.0" | "ocfl_1.0" => Ok(Self::V1_0),
            "1.1" | "v1.1" | "ocfl_1.1" => Ok(Self::V1_1),
            _ => Err(OcflError::InvalidNamaste(format!(
                "Unsupported OCFL version: {}",
                s
            ))),
        }
    }
}

/// User metadata in an OCFL version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct User {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
}

impl User {
    pub fn new(name: impl Into<String>, address: Option<String>) -> Self {
        Self {
            name: name.into(),
            address,
        }
    }
}

/// An OCFL version entry in inventory.json.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Version {
    pub created: String,
    pub state: BTreeMap<String, Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
}

impl Version {
    pub fn new(
        created: impl Into<String>,
        state: BTreeMap<String, Vec<String>>,
        message: Option<String>,
        user: Option<User>,
    ) -> Self {
        Self {
            created: created.into(),
            state,
            message,
            user,
        }
    }
}

/// The OCFL Inventory structure (`inventory.json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inventory {
    pub id: String,
    #[serde(rename = "type")]
    pub inventory_type: String,
    #[serde(rename = "digestAlgorithm")]
    pub digest_algorithm: DigestAlgorithm,
    pub head: String,
    #[serde(rename = "contentDirectory", skip_serializing_if = "Option::is_none")]
    pub content_directory: Option<String>,
    pub manifest: BTreeMap<String, Vec<String>>,
    pub versions: BTreeMap<String, Version>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fixity: Option<BTreeMap<String, BTreeMap<String, Vec<String>>>>,
}

impl Inventory {
    pub fn new(
        id: impl Into<String>,
        version: OcflVersion,
        digest_algorithm: DigestAlgorithm,
        content_directory: Option<String>,
    ) -> Self {
        Self {
            id: id.into(),
            inventory_type: version.inventory_type_uri().to_string(),
            digest_algorithm,
            head: "v1".to_string(),
            content_directory,
            manifest: BTreeMap::new(),
            versions: BTreeMap::new(),
            fixity: None,
        }
    }

    /// Gets the effective content directory name (defaults to "content").
    pub fn content_directory_name(&self) -> &str {
        self.content_directory.as_deref().unwrap_or("content")
    }

    /// Detects OCFL spec version from inventory type uri.
    pub fn ocfl_version(&self) -> Result<OcflVersion> {
        if self.inventory_type.contains("1.1") {
            Ok(OcflVersion::V1_1)
        } else if self.inventory_type.contains("1.0") {
            Ok(OcflVersion::V1_0)
        } else {
            Err(OcflError::InvalidInventory {
                id: self.id.clone(),
                reason: format!("Unknown inventory type: {}", self.inventory_type),
            })
        }
    }

    /// Serializes to pretty-printed JSON string.
    pub fn to_json_pretty(&self) -> Result<String> {
        serde_json::to_string_pretty(self).map_err(Into::into)
    }

    /// Deserializes from a JSON string.
    pub fn from_json(json_str: &str) -> Result<Self> {
        serde_json::from_str(json_str).map_err(Into::into)
    }
}

/// Helper for parsing and generating OCFL version strings (`v1`, `v2`, `v0001`, etc.).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionId {
    pub number: u64,
    pub padding: usize,
}

impl VersionId {
    pub fn new(number: u64, padding: usize) -> Self {
        Self { number, padding }
    }

    pub fn parse(s: &str) -> Result<Self> {
        if !s.starts_with('v') || s.len() < 2 {
            return Err(OcflError::InvalidVersionSequence(format!(
                "Version string '{}' does not start with 'v'",
                s
            )));
        }
        let num_str = &s[1..];
        let number = num_str.parse::<u64>().map_err(|_| {
            OcflError::InvalidVersionSequence(format!("Invalid version number in '{}'", s))
        })?;
        if number == 0 {
            return Err(OcflError::InvalidVersionSequence(
                "Version number must be >= 1".to_string(),
            ));
        }
        let padding = num_str.len();
        Ok(Self { number, padding })
    }

    pub fn next(&self) -> Self {
        Self {
            number: self.number + 1,
            padding: self.padding,
        }
    }

    pub fn to_string(&self) -> String {
        format!("v{:0width$}", self.number, width = self.padding)
    }
}

impl fmt::Display for VersionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

/// Namaste declaration management.
pub struct Namaste;

impl Namaste {
    /// Writes storage root Namaste file.
    pub fn write_root(fs: &dyn WritableFileSystem, dir: &str, version: OcflVersion) -> Result<()> {
        let filename = version.root_namaste_filename();
        let content = version.root_namaste_content();
        let path = fs_util::join_path(dir, &filename);
        fs_util::write_str(fs, &path, &content)?;
        Ok(())
    }

    /// Writes object Namaste file.
    pub fn write_object(fs: &dyn WritableFileSystem, dir: &str, version: OcflVersion) -> Result<()> {
        let filename = version.object_namaste_filename();
        let content = version.object_namaste_content();
        let path = fs_util::join_path(dir, &filename);
        fs_util::write_str(fs, &path, &content)?;
        Ok(())
    }

    /// Reads storage root Namaste file from a directory.
    pub fn read_root(fs: &dyn ReadOnlyFileSystem, dir: &str) -> Result<OcflVersion> {
        for version in &[OcflVersion::V1_1, OcflVersion::V1_0] {
            let path = fs_util::join_path(dir, &version.root_namaste_filename());
            if fs_util::exists(fs, &path) {
                let content = fs_util::read_to_string(fs, &path)?;
                if content.trim() == version.root_namaste_content().trim() {
                    return Ok(*version);
                }
            }
        }
        Err(OcflError::MissingNamaste(dir.to_string()))
    }

    /// Reads object Namaste file from a directory.
    pub fn read_object(fs: &dyn ReadOnlyFileSystem, dir: &str) -> Result<OcflVersion> {
        for version in &[OcflVersion::V1_1, OcflVersion::V1_0] {
            let path = fs_util::join_path(dir, &version.object_namaste_filename());
            if fs_util::exists(fs, &path) {
                let content = fs_util::read_to_string(fs, &path)?;
                if content.trim() == version.object_namaste_content().trim() {
                    return Ok(*version);
                }
            }
        }
        Err(OcflError::MissingNamaste(dir.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version_id() {
        let v1 = VersionId::parse("v1").unwrap();
        assert_eq!(v1.number, 1);
        assert_eq!(v1.padding, 1);
        assert_eq!(v1.next().to_string(), "v2");

        let v0001 = VersionId::parse("v0001").unwrap();
        assert_eq!(v0001.number, 1);
        assert_eq!(v0001.padding, 4);
        assert_eq!(v0001.next().to_string(), "v0002");
    }

    #[test]
    fn test_inventory_serde() {
        let mut inv = Inventory::new(
            "obj-001",
            OcflVersion::V1_1,
            DigestAlgorithm::Sha512,
            Some("content".to_string()),
        );
        let mut state = BTreeMap::new();
        state.insert("digest123".to_string(), vec!["file.txt".to_string()]);
        inv.versions.insert(
            "v1".to_string(),
            Version::new(
                "2026-12-22T19:00:00Z",
                state,
                Some("Initial version".to_string()),
                Some(User::new("Alice", Some("alice@example.com".to_string()))),
            ),
        );

        let json = inv.to_json_pretty().unwrap();
        assert!(json.contains("\"head\": \"v1\""));
        assert!(json.contains("https://ocfl.io/1.1/spec/#inventory"));

        let deserialized = Inventory::from_json(&json).unwrap();
        assert_eq!(deserialized.id, "obj-001");
        assert_eq!(deserialized.ocfl_version().unwrap(), OcflVersion::V1_1);
    }
}
