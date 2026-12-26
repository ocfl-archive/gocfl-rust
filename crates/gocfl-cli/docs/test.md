# `gocfl test` (alias: `fixtures`)

Runs `gocfl-rust` against a local OCFL test fixtures directory, discovering fixture layouts automatically, validating objects, optionally running content create/extract checks, and generating an optional Markdown report.

---

## Usage

```bash
gocfl test <FIXTURE_PATH> [OPTIONS]
# or using the alias:
gocfl fixtures <FIXTURE_PATH> [OPTIONS]
```

---

## Arguments & Options

| Argument / Option | Description |
| :--- | :--- |
| **`<FIXTURE_PATH>`** | Path to a local directory containing OCFL test fixtures. |
| **`-p, --object-path <NAME>`** | Filter execution to a single fixture folder name. |
| **`--skip-content`** | Skip content fixture create/extract checks and run validation only. |
| **`--report-md <FILE>`** | Write a Markdown test report (in English) to the specified file path. |

---

## Supported Fixture Layouts

Fixture discovery supports the standard OCFL fixture directory layouts:
- **Layout 1**: direct fixture subfolders
- **Layout 2 / 2b**: nested version/category fixture directories
- **Layout 3**: reference/content grouped fixture trees

---

## Current Limitations

- Only **local fixture directories** are currently supported. Local `.zip` archives and HTTP(S) `.zip` URLs are not yet integrated and return an explicit error message.
