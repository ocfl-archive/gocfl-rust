# `gocfl initconfig`

Initializes a `gocfl` TOML configuration file (default: `gocfl.toml`), optionally extracts default OCFL extension configuration templates, and runs `InitializableConfig::init_config` / `Autoconfigurable::autoconfig` hooks across registered extensions.

---

## Usage

```bash
gocfl initconfig [CONFIG_FOLDER] [OPTIONS]
```

If `CONFIG_FOLDER` is omitted, the current working directory is used.

---

## Options

| Option | Default | Description |
| :--- | :--- | :--- |
| **`[CONFIG_FOLDER]`** | `.` (cwd) | Target directory for the generated configuration file, extension templates, and scripts. |
| **`--toml <FILE>`** | `gocfl.toml` | Name or path of the TOML configuration file to write. |
| **`--extension-folder <DIR>`** | `extensions` | Folder (relative to `CONFIG_FOLDER` unless absolute) for extracted default extension templates. |
| **`--script-folder <DIR>`** | `scripts` | Folder (relative to `CONFIG_FOLDER` unless absolute) passed to `InitializableConfig::init_config` when `--scripts` is enabled. |
| **`--fullconfig`** | `false` | Write all configuration options instead of a minimal configuration. |
| **`--extensions`** | `false` | Extract default OCFL extension configuration templates (`config.json` files) from registered `DefaultConfigProvider` extensions. |
| **`--scripts`** | `false` | Enable script extraction (`InitializableConfig::init_config`) instead of probe-only `autoconfig`. |
| **`--storageroot-extensions <LIST>`** | `*` (all) | Comma-separated list of storage root default extension names to extract (`*` selects all). |
| **`--object-extensions <LIST>`** | `*` (all) | Comma-separated list of object default extension names to extract (`*` selects all). |

---

## Behavior

1. **Default Extension Templates (`--extensions`)**: Uses `ExtensionManager::write_default_configs_selected` to write files to `<extension-folder>/<scope>/<extension-name>/<relative-path>`. Prints warnings if explicitly requested extension names are not registered.
2. **Configuration Hooks**: Calls `ExtensionManager::run_config_hooks(script_folder)`:
   - When `--scripts` is set, calls `init_config(script_folder)` for extensions implementing `InitializableConfig`, falling back to `autoconfig()`.
   - Otherwise, calls `autoconfig()` for extensions implementing `Autoconfigurable`.
   - Emits any structured `ConfigNotice` entries (`info`, `warning`, `error`).
3. **TOML Output**: Writes `gocfl.toml` with the resolved paths and extension values. Well-known extension names are mapped to legacy section prefixes (`NNNN-thumbnail` -> `thumbnail`, `NNNN-indexer` -> `indexer`).

---

## Examples

### Extract all default extension templates and create `gocfl.toml`

```bash
gocfl initconfig ./my-config --extensions
```

### Extract only specific storage root and object defaults

```bash
gocfl initconfig ./my-config \
  --extensions \
  --storageroot-extensions=initial \
  --object-extensions=NNNN-gocfl-extension-manager
```
