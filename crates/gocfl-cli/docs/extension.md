# `gocfl extension`

Inspects registered OCFL extensions and their parameters.

---

## Subcommands

### 1. `gocfl extension list`
Lists all registered extensions dynamically from `ExtensionManager::registered_extensions()`, sorted by `(scope, name)`:

- Built-in extensions (`initial`, `NNNN-gocfl-extension-manager`) in both `storageroot` and `object` scopes
- Digest extensions (`0001-digest-algorithms`, `0009-digest-algorithms`) in the `object` scope
- Storage layout extensions (`0002`, `0003`, `0004`, `0006`, `0007`, `0010`, `0011`, `0012`) in the `storageroot` scope

```bash
gocfl extension list
```

Example output format:

```text
Available OCFL Extensions:

  - [storageroot] 0002-flat-direct-storage-layout: ...
  - [storageroot] initial: ...
  - [object] 0001-digest-algorithms: ...
  - [object] NNNN-gocfl-extension-manager: ...
```

### 2. `gocfl extension info`
Displays detailed documentation and default parameters for a specific numbered extension (`0001`, `0002`, `0003`, `0004`, `0006`, `0007`, `0009`, `0010`, `0011`, `0012`).

```bash
gocfl extension info --name 0003-hash-and-id-n-tuple-storage-layout
```
