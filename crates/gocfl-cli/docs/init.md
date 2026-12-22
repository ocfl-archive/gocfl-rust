# `gocfl init`

Initializes a new OCFL storage root repository on disk.

---

## Synopsis

```bash
gocfl init --root <PATH> [--version <1.0|1.1>] [--layout <LAYOUT_NAME>]
```

---

## Options

- `--root <PATH>`: Absolute or relative directory path for the OCFL repository.
- `--version <VERSION>`: OCFL specification version (`1.0` or `1.1`, default: `1.1`).
- `--layout <LAYOUT_NAME>`: Storage layout extension name (e.g. `0003-hash-and-id-n-tuple-storage-layout` or `0002-flat-direct-storage-layout`).

---

## Example

```bash
gocfl init --root /data/storage --layout 0003-hash-and-id-n-tuple-storage-layout
```
