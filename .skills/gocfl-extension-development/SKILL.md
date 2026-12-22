---
name: gocfl-extension-development
description: Guide for developing custom OCFL Storage Root and Object extensions for the gocfl library in Rust. Use when creating custom storage layouts, path mapping algorithms, or custom extension configurations in OCFL repositories.
---

# GOCFL Rust Extension Development

This skill provides comprehensive instructions for developing custom storage layout and object extensions for `gocfl-rust`.

---

## 1. Extension Traits Overview

In `gocfl-core::extension`, extensions are defined via modular Rust traits:

1. **`Extension`**: Base trait providing name, human-readable description, and JSON configuration serialization.
2. **`StorageLayoutExtension`**: Sub-trait for storage root layouts that map arbitrary OCFL object IDs to hierarchical directory paths.

```rust
use serde_json::Value;
use gocfl_core::error::Result;

pub trait Extension: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn to_json(&self) -> Result<Value>;
}

pub trait StorageLayoutExtension: Extension {
    fn build_storage_path(&self, object_id: &str) -> Result<String>;
}
```

---

## 2. Implementing a Custom Storage Layout Extension

Below is a complete, production-ready example of a custom layout extension that buckets object IDs into hashed 2-level directory trees.

### 2.1 Extension Implementation

```rust
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use gocfl_core::error::Result;
use gocfl_core::extension::{Extension, StorageLayoutExtension};

pub const CUSTOM_LAYOUT_NAME: &str = "0999-custom-hash-storage-layout";
pub const CUSTOM_LAYOUT_DESCRIPTION: &str = "Custom 2-tier SHA-256 storage root layout";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomLayoutConfig {
    #[serde(rename = "extensionName")]
    pub extension_name: String,
    pub tuple_size: usize,
    pub number_of_tuples: usize,
}

#[derive(Debug, Clone)]
pub struct CustomHashLayout {
    tuple_size: usize,
    number_of_tuples: usize,
}

impl CustomHashLayout {
    pub fn new(tuple_size: usize, number_of_tuples: usize) -> Self {
        Self {
            tuple_size,
            number_of_tuples,
        }
    }
}

impl Default for CustomHashLayout {
    fn default() -> Self {
        Self::new(3, 3)
    }
}

impl Extension for CustomHashLayout {
    fn name(&self) -> &str {
        CUSTOM_LAYOUT_NAME
    }

    fn description(&self) -> &str {
        CUSTOM_LAYOUT_DESCRIPTION
    }

    fn to_json(&self) -> Result<Value> {
        let config = CustomLayoutConfig {
            extension_name: self.name().to_string(),
            tuple_size: self.tuple_size,
            number_of_tuples: self.number_of_tuples,
        };
        Ok(serde_json::to_value(&config)?)
    }
}

impl StorageLayoutExtension for CustomHashLayout {
    fn build_storage_path(&self, object_id: &str) -> Result<String> {
        let mut hasher = Sha256::new();
        hasher.update(object_id.as_bytes());
        let hash_hex = hex::encode(hasher.finalize());

        let mut segments = Vec::new();
        for i in 0..self.number_of_tuples {
            let start = i * self.tuple_size;
            let end = start + self.tuple_size;
            if end <= hash_hex.len() {
                segments.push(&hash_hex[start..end]);
            }
        }

        // e.g. "a1b/2c3/4d5/my-object-id"
        let prefix = segments.join("/");
        Ok(format!("{}/{}", prefix, object_id))
    }
}
```

---

## 3. Extension Registration & ExtensionManager

The `ExtensionManager` in `gocfl-core` maintains the active registry of extensions:

```rust
use std::sync::Arc;
use gocfl_core::extension::ExtensionManager;
use gocfl_extensions::register_all_extensions;

// Initialize manager with standard extensions
let mut manager = ExtensionManager::new();
register_all_extensions(&mut manager);

// Register custom layout
let custom_layout = Arc::new(CustomHashLayout::new(2, 2));
manager.register_layout(custom_layout.clone());

// Check registered extensions
let layouts = manager.list_layouts();
assert!(layouts.contains(&CUSTOM_LAYOUT_NAME.to_string()));
```

---

## 4. Reading and Writing Extension Configs

`ExtensionManager` provides built-in helpers to persist and read extension configs to/from `<root>/extensions/<extension-name>/config.json`:

```rust
use std::path::Path;
use gocfl_core::extension::ExtensionManager;

// Write config.json
let root_path = Path::new("/var/data/ocfl-repo");
ExtensionManager::write_extension_config(root_path, custom_layout.as_ref())?;

// Read config.json
if let Some(config_json) = ExtensionManager::read_extension_config(root_path, CUSTOM_LAYOUT_NAME)? {
    println!("Loaded config: {}", config_json);
}

// Discover all extension names in extensions/ folder
let discovered = ExtensionManager::discover_extensions(root_path)?;
println!("Found extensions: {:?}", discovered);
```

---

## 5. Built-In Standard Extensions in `gocfl-extensions`

The `gocfl-extensions` crate provides ready-to-use implementations of all official OCFL Community Extensions:

| Extension Name | Implementation Struct | Description |
|---|---|---|
| `0002-flat-direct-storage-layout` | `FlatDirectLayout` | Object path equals raw or percent-encoded object ID directly. |
| `0003-hash-and-id-n-tuple-storage-layout` | `HashAndIdNTupleLayout` | N-tuple prefix derived from hash, followed by full object ID. |
| `0004-hashed-n-tuple-storage-layout` | `HashedNTupleLayout` | Path derived purely from hashed n-tuples. |
| `0006-flat-omit-prefix-storage-layout` | `FlatOmitPrefixLayout` | Flat direct layout with leading URI prefix stripped. |
| `0007-n-tuple-omit-prefix-storage-layout` | `NTupleOmitPrefixLayout` | N-tuple prefix layout with leading URI prefix stripped. |
| `0010-differential-n-tuple-omit-prefix-storage-layout` | `DifferentialNTupleOmitPrefixLayout` | Differential tuple segments with prefix removal. |
| `0011-direct-clean-path-layout` | `DirectCleanPathLayout` | Cleans object ID into safe filesystem paths directly. |
| `0012-hash-and-no-prefix-id-n-tuple-storage-layout` | `HashAndNoPrefixIdNTupleLayout` | Hash tuple prefix followed by prefix-stripped object ID. |

---

## 6. Testing Custom Extensions

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_custom_layout() {
        let layout = CustomHashLayout::new(3, 2);
        let path = layout.build_storage_path("urn:item:42").unwrap();
        assert_eq!(path.split('/').count(), 3); // tuple1 / tuple2 / id
    }
}
```
