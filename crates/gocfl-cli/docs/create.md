# `gocfl create`

Creates and initializes a new empty OCFL object.

---

## Synopsis

```bash
gocfl create --root <PATH> --id <OBJECT_ID> [--digest <ALGO>] [--version <1.0|1.1>]
```

---

## Options

- `--root <PATH>`: Repository root path (if layout is configured, the object path is resolved automatically).
- `--id <OBJECT_ID>`: Unique OCFL Object URI/Identifier (e.g. `ark:/12345/item01`).
- `--digest <ALGO>`: Primary digest algorithm (`sha512`, `sha256`, default: `sha512`).
- `--version <VERSION>`: OCFL specification version (`1.0` or `1.1`, default: `1.1`).

---

## Example

```bash
gocfl create --root /data/storage --id "ark:/12345/item01" --digest sha512
```
