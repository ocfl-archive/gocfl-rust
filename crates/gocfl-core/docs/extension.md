# Extension Framework & Traits (`gocfl_core::extension`)

The `gocfl-core` crate defines the trait contracts, built-in manager extensions, configuration/autoconfig hooks, and `ExtensionManager` registry for OCFL extensions.

---

## 1. Extension Traits Hierarchy

```mermaid
classDiagram
    class Extension {
        <<trait>>
        +name() &str
        +description() &str
        +to_json() Result~Value~
        +as_default_config_provider() Option~&dyn DefaultConfigProvider~
        +as_initializable_config() Option~&dyn InitializableConfig~
        +as_autoconfigurable() Option~&dyn Autoconfigurable~
    }

    class StorageLayoutExtension {
        <<trait>>
        +build_storage_path(object_id) Result~String~
    }

    class DefaultConfigProvider {
        <<trait>>
        +default_configs() Result~Vec~DefaultExtensionFile~~
    }

    class InitializableConfig {
        <<trait>>
        +init_config(script_folder) Result~AutoconfigResult~
    }

    class Autoconfigurable {
        <<trait>>
        +autoconfig() Result~AutoconfigResult~
    }

    Extension <|-- StorageLayoutExtension
    Extension <|-- DefaultConfigProvider
    Extension <|-- InitializableConfig
    Extension <|-- Autoconfigurable
```

---

## 2. Scopes, Built-in Extensions & Config Types

- **`ExtensionScope`**: `StorageRoot` (`"storageroot"`) or `Object` (`"object"`).
- **Built-in extensions** (registered via `ExtensionManager::register_builtins()`):
  - `InitialExtension` (`"initial"` / `DEFAULT_EXTENSION_INITIAL_NAME`): pointer extension referencing `NNNN-gocfl-extension-manager`, providing default `storageroot` and `object` configs.
  - `GocflExtensionManagerExtension` (`"NNNN-gocfl-extension-manager"` / `DEFAULT_EXTENSION_MANAGER_NAME`): extension manager providing default `storageroot` and `object` configs.
- **Configuration & Hook Types**:
  - `DefaultExtensionFile`: embedded default file (`scope`, `extension_name`, `relative_path`, `content`).
  - `NoticeLevel` (`Info`, `Warning`, `Error`), `ConfigNotice`, and `AutoconfigResult` (with `add_notice`, `add_info`, `add_warning`, `add_error`, `has_warnings`, `merge`).
  - `RegisteredExtension`: `(scope, name, extension)` entry returned in deterministic sorted order.
  - `LoadedExtensionConfig`: result of `read_extension_config_with_fallback`, which infers `extensionName` from the directory name in non-strict mode and emits `E068` (mapped to `E000` in OCFL 1.1).

---

## 3. `ExtensionManager` Registry & Lifecycle

```rust
use filesystem_core::LocalFileSystem;
use gocfl_core::extension::{ExtensionManager, ExtensionScope};
use gocfl_extensions::register_all_extensions;

let mut manager = ExtensionManager::new();
register_all_extensions(&mut manager);

// Sorted listing across scopes
for entry in manager.registered_extensions() {
    println!("[{}] {}", entry.scope, entry.name);
}

// Lookup a layout extension
if let Some(layout_ext) = manager.get_layout("0003-hash-and-id-n-tuple-storage-layout") {
    let storage_path = layout_ext.build_storage_path("ark:/12345/item01")?;
    println!("Calculated layout path: {}", storage_path);
}

// Lookup a scoped extension
let _initial = manager.get_extension(ExtensionScope::StorageRoot, "initial");

// Write default extension configs and run init_config / autoconfig hooks
let fs = LocalFileSystem::new("./config/extensions")?;
let (written, warnings) = manager.write_default_configs_selected(
    &fs,
    "",
    &["*".to_string()],
    &["*".to_string()],
)?;
let hook_result = manager.run_config_hooks(Some("./config/scripts"))?;
```
