# `gocfl add`

Stages files and commits a new version (e.g. `v1`, `v2`) to an existing OCFL object.

---

## Synopsis

```bash
gocfl add --root <PATH> --id <OBJECT_ID> --file <SRC_FILE> [--target <TARGET_PATH>] [--message <MSG>] [--user-name <NAME>] [--user-address <ADDR>]
```

---

## Options

- `--root <PATH>`: Storage root path.
- `--id <OBJECT_ID>`: OCFL Object identifier.
- `--file <SRC_FILE>`: Path to local source file to add.
- `--target <TARGET_PATH>`: Logical destination path in the object (defaults to filename).
- `--message <MSG>`: Version commit message (e.g. "Initial deposit").
- `--user-name <NAME>`: Name of user committing the version.
- `--user-address <ADDR>`: Optional URI or email of the user (e.g. `mailto:alice@example.com`).

---

## Example

```bash
gocfl add \
  --root /data/storage \
  --id "ark:/12345/item01" \
  --file /tmp/report.pdf \
  --target "reports/annual_report.pdf" \
  --message "Add annual report" \
  --user-name "Alice"
```
