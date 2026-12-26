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
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result};
use filesystem_core::{LocalFileSystem, WritableFileSystem};
use gocfl_core::extension::{AutoconfigResult, ExtensionManager};

#[derive(Debug, Clone)]
pub struct InitConfigOptions {
    pub config_folder: Option<PathBuf>,
    pub toml_file: String,
    pub extension_folder: String,
    pub script_folder: String,
    pub full_config: bool,
    pub extract_extensions: bool,
    pub extract_scripts: bool,
    pub storageroot_extensions: Vec<String>,
    pub object_extensions: Vec<String>,
}

/// Maps well-known extension names to their legacy TOML configuration section prefixes.
pub fn extension_config_prefix(ext_name: &str) -> &str {
    match ext_name {
        "NNNN-thumbnail" => "thumbnail",
        "NNNN-indexer" => "indexer",
        other => other,
    }
}

/// Parses a serialized slice string (e.g. `"[a b]"`) into a list of strings.
pub fn parse_string_slice_value(val: &str) -> Vec<String> {
    let trimmed = val.trim();
    if trimmed.is_empty() || trimmed == "[]" {
        return Vec::new();
    }
    if let Some(inner) = trimmed.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
        return inner.split_whitespace().map(ToString::to_string).collect();
    }
    vec![trimmed.to_string()]
}

fn toml_quote(s: &str) -> String {
    let escaped = s
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t");
    format!("\"{}\"", escaped)
}

fn normalize_slash(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn resolve_path(base: &Path, raw: &str) -> PathBuf {
    let p = PathBuf::from(raw);
    if p.is_absolute() {
        p
    } else {
        base.join(p)
    }
}

fn format_toml_config(values: &BTreeMap<String, String>, full_config: bool) -> String {
    let mut sections: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();

    for (key, val) in values {
        let (section, field) = match key.split_once('.') {
            Some((s, f)) => (s.to_string(), f.to_string()),
            None => (String::new(), key.clone()),
        };
        let formatted_val = if (section == "thumbnail"
            && (field.ends_with(".mime") || field.ends_with(".pronoms")))
            || (val.trim_start().starts_with('[') && val.trim_end().ends_with(']'))
        {
            let items = parse_string_slice_value(val);
            let inner: Vec<String> = items.iter().map(|i| toml_quote(i)).collect();
            format!("[{}]", inner.join(", "))
        } else if val == "true" || val == "false" {
            val.clone()
        } else {
            toml_quote(val)
        };
        sections.entry(section).or_default().push((field, formatted_val));
    }

    let mut out = String::new();
    if let Some(root_entries) = sections.remove("") {
        for (k, v) in root_entries {
            out.push_str(&format!("{} = {}\n", k, v));
        }
        if !sections.is_empty() {
            out.push('\n');
        }
    }

    if full_config && !sections.contains_key("log") {
        sections
            .entry("log".to_string())
            .or_default()
            .push(("level".to_string(), toml_quote("info")));
    }

    for (section, entries) in sections {
        out.push_str(&format!("[{}]\n", section));
        for (k, v) in entries {
            let key_repr = if k.contains('.') {
                toml_quote(&k)
            } else {
                k
            };
            out.push_str(&format!("{} = {}\n", key_repr, v));
        }
        out.push('\n');
    }

    out
}

fn open_local_rw(path: &Path, create_if_missing: bool) -> Result<Arc<dyn WritableFileSystem>> {
    if create_if_missing && !path.exists() {
        fs::create_dir_all(path)
            .with_context(|| format!("Failed to create directory {}", path.display()))?;
    }
    let fs = LocalFileSystem::new(path)
        .with_context(|| format!("Failed to open local filesystem at {}", path.display()))?;
    Ok(Arc::new(fs))
}

fn print_notices(result: &AutoconfigResult) {
    if !result.notices.is_empty() {
        println!("Notices:");
        for notice in &result.notices {
            println!("  - {}", notice);
        }
    }
}

pub fn run_initconfig(manager: &ExtensionManager, opts: InitConfigOptions) -> Result<()> {
    let config_folder = match opts.config_folder {
        Some(p) => p,
        None => std::env::current_dir().context("Cannot determine current directory")?,
    };

    let extension_folder = resolve_path(&config_folder, &opts.extension_folder);
    let script_folder = resolve_path(&config_folder, &opts.script_folder);
    let toml_path = resolve_path(&config_folder, &opts.toml_file);

    let mut config_values: BTreeMap<String, String> = BTreeMap::new();
    config_values.insert("log.level".to_string(), "info".to_string());
    if opts.full_config {
        config_values.insert("add.user".to_string(), String::new());
        config_values.insert("add.message".to_string(), String::new());
        config_values.insert("update.user".to_string(), String::new());
        config_values.insert("update.message".to_string(), String::new());
    }

    let sr_selected = if opts.storageroot_extensions.is_empty() {
        vec!["*".to_string()]
    } else {
        opts.storageroot_extensions
    };
    let obj_selected = if opts.object_extensions.is_empty() {
        vec!["*".to_string()]
    } else {
        opts.object_extensions
    };

    if opts.extract_extensions {
        let write_fs = open_local_rw(&extension_folder, true)?;
        let (written, warnings) = manager
            .write_default_configs_selected(write_fs.as_ref(), "", &sr_selected, &obj_selected)
            .with_context(|| {
                format!(
                    "Failed to write default extension configs to {}",
                    extension_folder.display()
                )
            })?;
        println!(
            "Wrote {} default extension config file(s) to {}",
            written.len(),
            extension_folder.display()
        );
        for path in written {
            println!("  - {}", path);
        }
        for warn in warnings {
            eprintln!("warning: {}", warn);
        }

        config_values.insert(
            "init.storagerootextensions".to_string(),
            normalize_slash(&extension_folder.join("storageroot")),
        );
        config_values.insert(
            "add.objectextensions".to_string(),
            normalize_slash(&extension_folder.join("object")),
        );
    }

    let script_folder_arg = if opts.extract_scripts {
        Some(normalize_slash(&script_folder))
    } else {
        None
    };
    let result = manager.run_config_hooks(script_folder_arg.as_deref())?;
    print_notices(&result);

    for (k, v) in &result.values {
        let mapped = if let Some((prefix, rest)) = k.split_once('.') {
            format!("{}.{}", extension_config_prefix(prefix), rest)
        } else {
            k.clone()
        };
        config_values.insert(mapped, v.clone());
    }

    if !result.values.is_empty() {
        println!("Generated config values:");
        for (k, v) in &result.values {
            println!("  {} = {}", k, v);
        }
    }

    if let Some(parent) = toml_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .with_context(|| format!("Cannot create config directory {}", parent.display()))?;
        }
    }
    let toml_content = format_toml_config(&config_values, opts.full_config);
    fs::write(&toml_path, toml_content)
        .with_context(|| format!("Cannot write config file {}", toml_path.display()))?;
    println!("Wrote config file to {}", toml_path.display());

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extension_config_prefix() {
        assert_eq!(extension_config_prefix("NNNN-thumbnail"), "thumbnail");
        assert_eq!(extension_config_prefix("NNNN-indexer"), "indexer");
        assert_eq!(extension_config_prefix("other-ext"), "other-ext");
    }

    #[test]
    fn test_parse_string_slice_value() {
        assert!(parse_string_slice_value("").is_empty());
        assert!(parse_string_slice_value("[]").is_empty());
        assert_eq!(
            parse_string_slice_value("[image/png image/jpeg]"),
            vec!["image/png", "image/jpeg"]
        );
        assert_eq!(parse_string_slice_value("single"), vec!["single"]);
    }

    #[test]
    fn test_format_toml_config() {
        let mut vals = BTreeMap::new();
        vals.insert("log.level".to_string(), "info".to_string());
        vals.insert(
            "init.storagerootextensions".to_string(),
            "/tmp/ext/storageroot".to_string(),
        );
        vals.insert("thumbnail.enabled".to_string(), "true".to_string());
        vals.insert(
            "thumbnail.function.img.mime".to_string(),
            "[image/png image/jpeg]".to_string(),
        );

        let toml = format_toml_config(&vals, false);
        assert!(toml.contains("[init]\nstoragerootextensions = \"/tmp/ext/storageroot\""));
        assert!(toml.contains("[log]\nlevel = \"info\""));
        assert!(toml.contains("enabled = true"));
        assert!(toml.contains("\"function.img.mime\" = [\"image/png\", \"image/jpeg\"]"));
    }
}
