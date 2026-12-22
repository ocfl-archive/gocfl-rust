# `gocfl extract`

Extracts files from an OCFL object version to a destination directory.

---

## Synopsis

```bash
gocfl extract --root <PATH> --id <OBJECT_ID> --dest <DEST_DIR> [--version <VERSION>]
```

---

## Options

- `--root <PATH>`: Storage root path.
- `--id <OBJECT_ID>`: OCFL Object identifier.
- `--dest <DEST_DIR>`: Target directory on disk where files will be unpacked.
- `--version <VERSION>`: Specific version to extract (e.g. `v1`, `v2`). Defaults to latest (`HEAD`).

---

## Example

```bash
gocfl extract --root /data/storage --id "ark:/12345/item01" --dest /tmp/extracted --version v1
```
