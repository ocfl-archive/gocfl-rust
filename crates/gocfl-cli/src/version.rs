/*
 * Copyright 2026 University Library Basel
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */
use std::collections::BTreeMap;

const CLI_CARGO_TOML: &str = include_str!("../Cargo.toml");
const WORKSPACE_CARGO_TOML: &str = include_str!("../../../Cargo.toml");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DependencyInfo {
    pub name: String,
    pub version: String,
    pub replace: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct BuildMeta {
    pub package: String,
    pub version: String,
    pub rust_version: Option<String>,
    pub vcs_revision: Option<String>,
    pub vcs_time: Option<String>,
    pub vcs_modified: Option<String>,
}

impl BuildMeta {
    pub fn current() -> Self {
        Self {
            package: env!("CARGO_PKG_NAME").to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            rust_version: option_env!("GOCFL_RUSTC_VERSION").map(ToString::to_string),
            vcs_revision: option_env!("GOCFL_VCS_REVISION").map(ToString::to_string),
            vcs_time: option_env!("GOCFL_VCS_TIME").map(ToString::to_string),
            vcs_modified: option_env!("GOCFL_VCS_MODIFIED").map(ToString::to_string),
        }
    }
}

fn parse_quoted_field(value: &str, key: &str) -> Option<String> {
    let inner = value.trim().strip_prefix('{')?.strip_suffix('}')?;
    for part in inner.split(',') {
        let (k, v) = part.split_once('=')?;
        if k.trim() == key {
            let trimmed = v.trim();
            if let Some(s) = trimmed.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
                return Some(s.to_string());
            }
        }
    }
    None
}

fn parse_dep_value(raw: &str) -> (Option<String>, Option<String>) {
    let trimmed = raw.trim();
    if let Some(s) = trimmed.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
        return (Some(s.to_string()), None);
    }
    let version = parse_quoted_field(trimmed, "version");
    let path = parse_quoted_field(trimmed, "path");
    (version, path)
}

fn parse_toml_section(toml: &str, target_section: &str) -> Vec<(String, String)> {
    let mut section = String::new();
    let mut entries = Vec::new();
    for raw_line in toml.lines() {
        let line = raw_line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_string();
            continue;
        }
        if section == target_section {
            if let Some((k, v)) = line.split_once('=') {
                entries.push((k.trim().to_string(), v.trim().to_string()));
            }
        }
    }
    entries
}

/// Parses direct dependencies from a crate's `Cargo.toml`, resolving `.workspace = true`
/// entries against the workspace root `Cargo.toml`.
pub fn parse_direct_dependencies(cli_toml: &str, workspace_toml: &str) -> Vec<DependencyInfo> {
    let mut ws_deps: BTreeMap<String, (Option<String>, Option<String>)> = BTreeMap::new();
    for (name, val) in parse_toml_section(workspace_toml, "workspace.dependencies") {
        ws_deps.insert(name, parse_dep_value(&val));
    }

    let mut deps = Vec::new();
    for (name, val) in parse_toml_section(cli_toml, "dependencies") {
        if let Some(pkg) = name.strip_suffix(".workspace") {
            if val == "true" {
                let (ver, path) = ws_deps.get(pkg).cloned().unwrap_or((None, None));
                deps.push(DependencyInfo {
                    name: pkg.to_string(),
                    version: ver.unwrap_or_else(|| "*".to_string()),
                    replace: path,
                });
                continue;
            }
        }
        let (ver, path) = parse_dep_value(&val);
        deps.push(DependencyInfo {
            name,
            version: ver.unwrap_or_else(|| "*".to_string()),
            replace: path,
        });
    }
    deps
}

/// Formats build metadata and direct dependencies in a `go.mod`-like format matching `gocfl version`.
pub fn format_version_info_with_meta(
    meta: &BuildMeta,
    cli_toml: &str,
    workspace_toml: &str,
) -> String {
    let mut out = String::new();
    if !meta.package.is_empty() {
        if !meta.version.is_empty() {
            out.push_str(&format!("module {} v{}\n", meta.package, meta.version));
        } else {
            out.push_str(&format!("module {}\n", meta.package));
        }
    }
    if let Some(ref rust_ver) = meta.rust_version {
        out.push_str(&format!("rust {}\n", rust_ver));
    }
    if let Some(ref rev) = meta.vcs_revision {
        out.push_str(&format!("vcs.revision {}\n", rev));
    }
    if let Some(ref t) = meta.vcs_time {
        out.push_str(&format!("vcs.time {}\n", t));
    }
    if let Some(ref m) = meta.vcs_modified {
        out.push_str(&format!("vcs.modified {}\n", m));
    }

    let deps = parse_direct_dependencies(cli_toml, workspace_toml);
    if !deps.is_empty() {
        out.push_str("\nrequire (\n");
        for dep in deps {
            out.push_str(&format!("\t{} {}", dep.name, dep.version));
            if let Some(ref rep) = dep.replace {
                out.push_str(&format!(" => {}", rep));
            }
            out.push('\n');
        }
        out.push_str(")\n");
    }

    out
}

pub fn format_version_info() -> String {
    format_version_info_with_meta(&BuildMeta::current(), CLI_CARGO_TOML, WORKSPACE_CARGO_TOML)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_direct_dependencies() {
        let ws = r#"
[workspace.dependencies]
gocfl-core = { path = "crates/gocfl-core", version = "0.1.0" }
clap = { version = "4.5", features = ["derive"] }
anyhow = "1.0"
"#;
        let cli = r#"
[package]
name = "gocfl-cli"

[dependencies]
gocfl-core.workspace = true
clap.workspace = true
anyhow.workspace = true
custom = "2.3.4"
"#;
        let deps = parse_direct_dependencies(cli, ws);
        assert_eq!(
            deps,
            vec![
                DependencyInfo {
                    name: "gocfl-core".to_string(),
                    version: "0.1.0".to_string(),
                    replace: Some("crates/gocfl-core".to_string()),
                },
                DependencyInfo {
                    name: "clap".to_string(),
                    version: "4.5".to_string(),
                    replace: None,
                },
                DependencyInfo {
                    name: "anyhow".to_string(),
                    version: "1.0".to_string(),
                    replace: None,
                },
                DependencyInfo {
                    name: "custom".to_string(),
                    version: "2.3.4".to_string(),
                    replace: None,
                },
            ]
        );
    }

    #[test]
    fn test_format_version_info_with_meta() {
        let meta = BuildMeta {
            package: "gocfl-cli".to_string(),
            version: "0.1.0".to_string(),
            rust_version: Some("rustc 1.85.0".to_string()),
            vcs_revision: Some("abcdef123456".to_string()),
            vcs_time: Some("2026-12-26T12:00:00Z".to_string()),
            vcs_modified: Some("false".to_string()),
        };
        let ws = r#"
[workspace.dependencies]
gocfl-core = { path = "crates/gocfl-core", version = "0.1.0" }
anyhow = "1.0"
"#;
        let cli = r#"
[dependencies]
gocfl-core.workspace = true
anyhow.workspace = true
"#;
        let output = format_version_info_with_meta(&meta, cli, ws);
        assert_eq!(
            output,
            "module gocfl-cli v0.1.0\n\
rust rustc 1.85.0\n\
vcs.revision abcdef123456\n\
vcs.time 2026-12-26T12:00:00Z\n\
vcs.modified false\n\
\n\
require (\n\
\tgocfl-core 0.1.0 => crates/gocfl-core\n\
\tanyhow 1.0\n\
)\n"
        );
    }
}
