# `gocfl version`

Displays build metadata, VCS information, and direct workspace/crate dependencies in a `go.mod`-style format (aligned with Go's `gocfl version`).

---

## Usage

```bash
gocfl version
```

---

## Output Format

The command prints:
- `module`: crate name and version from `Cargo.toml`
- `rust`: compiler version captured at build time via `build.rs` (`GOCFL_RUSTC_VERSION`)
- `vcs.revision`, `vcs.time`, `vcs.modified`: Git metadata captured at build time (when built inside a Git repository)
- `require (...)`: direct dependencies parsed from `crates/gocfl-cli/Cargo.toml` and resolved against the workspace root `Cargo.toml` (local path dependencies are shown with `=> <path>`)

### Example Output

```text
module gocfl-cli v0.1.0
rust rustc 1.100.0
vcs.revision 93282669a3a0435ad1e4ab826927db2fc4e57e6f
vcs.time 2026-12-26T18:00:00+01:00
vcs.modified false

require (
	gocfl-core 0.1.0 => crates/gocfl-core
	gocfl-extensions 0.1.0 => crates/gocfl-extensions
	...
)
```
