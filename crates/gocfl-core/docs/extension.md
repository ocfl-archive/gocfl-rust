# Extension Framework & Traits (`gocfl_core::extension`)

The `gocfl-core` crate defines the trait contracts and dynamic registry for OCFL extensions.

---

## 1. Extension Traits Hierarchy

```mermaid
classDiagram
    class Extension {
        <<trait>>
        +name() &str
        +description() &str
        +config_json() Result~String~
    }

    class StorageRootExtension {
        <<trait>>
        +build_storage_root_path(object_id) Result~String~
    }

    class FixityDigestExtension {
        <<trait>>
        +supported_algorithms() Vec~DigestAlgorithm~
    }

    class ObjectExtension {
        <<trait>>
        +on_version_commit(object, version) Result~()~
    }

    Extension <|-- StorageRootExtension
    Extension <|-- FixityDigestExtension
    Extension <|-- ObjectExtension
```

---

## 2. Dynamic Extension Registry

```rust
use gocfl_core::extension::{ExtensionRegistry, StorageRootExtension};
use std::sync::Arc;

let mut registry = ExtensionRegistry::new();

// Discover or instantiate extension from layout declaration
if let Some(layout_ext) = registry.get_storage_root_layout("0003-hash-and-id-n-tuple-storage-layout") {
    let storage_path = layout_ext.build_storage_root_path("ark:/12345/item01")?;
    println!("Calculated layout path: {}", storage_path);
}
```
