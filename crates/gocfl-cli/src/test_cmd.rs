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
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{bail, Context, Result};
use chrono::{DateTime, SecondsFormat, Utc};
use filesystem_core::LocalFileSystem;
use gocfl_core::extension::ExtensionManager;
use gocfl_core::object::OcflObject;
use gocfl_core::spec::{OcflVersion, User};
use gocfl_core::storageroot::StorageRoot;
use gocfl_core::validation::ValidationReport;
use gocfl_utils::DigestAlgorithm;
use regex::Regex;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Category {
    Bad,
    Good,
    Warn,
}

impl Category {
    pub fn as_str(&self) -> &'static str {
        match self {
            Category::Good => "good",
            Category::Warn => "warn",
            Category::Bad => "bad",
        }
    }
}

impl fmt::Display for Category {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fixture {
    pub version: Option<OcflVersion>,
    pub category: Category,
    pub name: String,
    pub path: PathBuf,
}

impl Fixture {
    pub fn format_label(&self) -> String {
        if let Some(ver) = self.version {
            format!("{}/{}/{}", ver, self.category, self.name)
        } else {
            format!("{}/{}", self.category, self.name)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentFixture {
    pub version: OcflVersion,
    pub name: String,
    pub path: PathBuf,
    pub versions: Vec<String>,
    pub root_path: PathBuf,
}

#[derive(Debug, Clone, Default)]
pub struct Plan {
    pub validation: Vec<Fixture>,
    pub content: Vec<ContentFixture>,
}

#[derive(Debug, Clone)]
pub struct TestResult {
    pub kind: String,
    pub version: Option<OcflVersion>,
    pub category: Category,
    pub label: String,
    pub status: String,
    pub diagnostics: Vec<String>,
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct ReportMeta {
    pub generated_at: DateTime<Utc>,
    pub source: String,
    pub source_type: String,
    pub platform: String,
    pub rust_version: String,
    pub filter: String,
    pub skip_content: bool,
    pub windows_warn: bool,
}

fn category_definitions() -> &'static [(Category, &'static [&'static str])] {
    &[
        (Category::Good, &["good-objects", "objects"]),
        (Category::Warn, &["warn-objects", "good-warn"]),
        (Category::Bad, &["bad-objects", "bad"]),
    ]
}

fn list_subdirs(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut dirs = Vec::new();
    for entry in fs::read_dir(dir)
        .with_context(|| format!("cannot read dir '{}'", dir.display()))?
    {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            dirs.push(entry.path());
        }
    }
    dirs.sort();
    Ok(dirs)
}

fn dir_names(dirs: &[PathBuf]) -> BTreeSet<String> {
    dirs.iter()
        .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .collect()
}

fn has_version_dirs(names: &BTreeSet<String>) -> bool {
    names.contains("1.0") || names.contains("1.1")
}

fn is_version_fixture_dir(names: &BTreeSet<String>) -> bool {
    if names.contains("content") {
        return true;
    }
    for (_, candidates) in category_definitions() {
        for &c in *candidates {
            if names.contains(c) {
                return true;
            }
        }
    }
    false
}

fn infer_ocfl_version(dir_name: &str) -> OcflVersion {
    match dir_name {
        "1.0" => OcflVersion::V1_0,
        "1.1" => OcflVersion::V1_1,
        _ => OcflVersion::V1_1,
    }
}

fn infer_category_from_dir_name(dir_name: &str) -> Option<Category> {
    for (cat, candidates) in category_definitions() {
        if candidates.contains(&dir_name) {
            return Some(*cat);
        }
    }
    None
}

pub fn expected_fixture_codes(name: &str, severity: char) -> Vec<String> {
    let mut codes = Vec::new();
    for part in name.split('_') {
        let bytes = part.as_bytes();
        if bytes.len() != 4
            || bytes[0] as char != severity
            || !bytes[1].is_ascii_digit()
            || !bytes[2].is_ascii_digit()
            || !bytes[3].is_ascii_digit()
        {
            break;
        }
        codes.push(part.to_string());
    }
    codes
}

fn infer_category_from_fixture_name(name: &str) -> Category {
    if !expected_fixture_codes(name, 'E').is_empty() {
        Category::Bad
    } else if !expected_fixture_codes(name, 'W').is_empty() {
        Category::Warn
    } else {
        Category::Good
    }
}

fn content_fixture_versions(fixture_dir: &Path) -> Result<Vec<String>> {
    let re = Regex::new(r"^v([1-9][0-9]*)$").unwrap();
    let mut numbered: Vec<(usize, String)> = Vec::new();
    for sub in list_subdirs(fixture_dir)? {
        let name = match sub.file_name() {
            Some(n) => n.to_string_lossy().into_owned(),
            None => continue,
        };
        if let Some(caps) = re.captures(&name) {
            let num: usize = caps[1].parse()?;
            numbered.push((num, name));
        }
    }
    if numbered.is_empty() {
        bail!("no vN version directories found");
    }
    numbered.sort_by_key(|(n, _)| *n);
    let mut versions = Vec::with_capacity(numbered.len());
    for (i, (num, name)) in numbered.into_iter().enumerate() {
        if num != i + 1 {
            bail!(
                "version sequence must start at v1 and be continuous: found {} at position {}",
                name,
                i + 1
            );
        }
        versions.push(name);
    }
    Ok(versions)
}

fn discover_version_fixtures(
    ver_path: &Path,
    ocfl_version: OcflVersion,
    plan: &mut Plan,
) -> Result<()> {
    let available = dir_names(&list_subdirs(ver_path)?);

    for (category, candidates) in category_definitions() {
        for &dir_name in *candidates {
            if !available.contains(dir_name) {
                continue;
            }
            let cat_path = ver_path.join(dir_name);
            for sub in list_subdirs(&cat_path)? {
                let name = match sub.file_name() {
                    Some(n) => n.to_string_lossy().into_owned(),
                    None => continue,
                };
                plan.validation.push(Fixture {
                    version: Some(ocfl_version),
                    category: *category,
                    name,
                    path: sub,
                });
            }
        }
    }

    if available.contains("content") {
        let content_path = ver_path.join("content");
        for sub in list_subdirs(&content_path)? {
            let name = match sub.file_name() {
                Some(n) => n.to_string_lossy().into_owned(),
                None => continue,
            };
            let versions = content_fixture_versions(&sub)
                .with_context(|| format!("invalid content fixture '{}'", sub.display()))?;
            plan.content.push(ContentFixture {
                version: ocfl_version,
                name,
                path: sub,
                versions,
                root_path: ver_path.to_path_buf(),
            });
        }
    }

    Ok(())
}

fn sort_plan(plan: &mut Plan) {
    plan.validation.sort_by(|a, b| {
        let va = a.version.map(|v| v.to_string()).unwrap_or_default();
        let vb = b.version.map(|v| v.to_string()).unwrap_or_default();
        va.cmp(&vb)
            .then_with(|| a.category.cmp(&b.category))
            .then_with(|| a.name.cmp(&b.name))
    });
    plan.content.sort_by(|a, b| {
        a.version
            .to_string()
            .cmp(&b.version.to_string())
            .then_with(|| a.name.cmp(&b.name))
    });
}

/// Discovers validation and content fixtures from a root directory supporting:
/// - Layout 1: fixture root with `1.0` / `1.1` subdirectories
/// - Layout 2: single version directory with `good-objects`, `warn-objects`, `bad-objects`, `content`
/// - Layout 2b: single wrapper directory (e.g. extracted GitHub archive folder)
/// - Layout 3: flat directory of OCFL object fixtures
pub fn discover_plan(root: &Path) -> Result<Plan> {
    let subdirs = list_subdirs(root)?;
    let available = dir_names(&subdirs);
    let mut plan = Plan::default();

    // Layout 1
    let mut version_dirs = Vec::new();
    for ver in [OcflVersion::V1_0, OcflVersion::V1_1] {
        if available.contains(&ver.to_string()) {
            version_dirs.push(ver);
        }
    }
    if !version_dirs.is_empty() {
        for ver in version_dirs {
            discover_version_fixtures(&root.join(ver.to_string()), ver, &mut plan)?;
        }
        sort_plan(&mut plan);
        return Ok(plan);
    }

    // Layout 2
    if is_version_fixture_dir(&available) {
        let base_name = root
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let ver = infer_ocfl_version(&base_name);
        discover_version_fixtures(root, ver, &mut plan)?;
        sort_plan(&mut plan);
        return Ok(plan);
    }

    // Layout 2b
    if subdirs.len() == 1 {
        let sub_root = &subdirs[0];
        if let Ok(nested) = list_subdirs(sub_root) {
            let nested_names = dir_names(&nested);
            if has_version_dirs(&nested_names) || is_version_fixture_dir(&nested_names) {
                return discover_plan(sub_root);
            }
        }
    }

    // Layout 3
    let base_name = root
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let base_cat = infer_category_from_dir_name(&base_name);
    for sub in subdirs {
        let name = match sub.file_name() {
            Some(n) => n.to_string_lossy().into_owned(),
            None => continue,
        };
        let category = base_cat.unwrap_or_else(|| infer_category_from_fixture_name(&name));
        plan.validation.push(Fixture {
            version: None,
            category,
            name,
            path: sub,
        });
    }
    sort_plan(&mut plan);
    Ok(plan)
}

fn collect_report_codes(report: &ValidationReport) -> Vec<String> {
    let mut set = BTreeSet::new();
    for issue in &report.errors {
        let code = issue.code.trim();
        if !code.is_empty() {
            set.insert(code.to_string());
        }
    }
    for issue in &report.warnings {
        let code = issue.code.trim();
        if !code.is_empty() {
            set.insert(code.to_string());
        }
    }
    set.into_iter().collect()
}

pub fn evaluate_diagnostics(fixture: &Fixture, codes: &[String]) -> Vec<String> {
    let code_set: BTreeSet<&str> = codes.iter().map(String::as_str).collect();
    let has_error = codes.iter().any(|c| c.starts_with('E'));
    let mut failures = Vec::new();

    match fixture.category {
        Category::Good => {
            if has_error {
                failures.push("valid object reported OCFL error diagnostics".to_string());
            }
        }
        Category::Warn => {
            if has_error {
                failures.push("warning fixture reported OCFL error diagnostics".to_string());
            }
            let expected = expected_fixture_codes(&fixture.name, 'W');
            if expected.is_empty() {
                failures.push("no expected W-code prefix found in fixture name".to_string());
            } else {
                for code in expected {
                    if !code_set.contains(code.as_str()) {
                        failures.push(format!("missing expected diagnostic code {}", code));
                    }
                }
            }
        }
        Category::Bad => {
            let expected = expected_fixture_codes(&fixture.name, 'E');
            if expected.is_empty() {
                failures.push("no expected E-code prefix found in fixture name".to_string());
            } else {
                for code in expected {
                    if !code_set.contains(code.as_str()) {
                        failures.push(format!("missing expected diagnostic code {}", code));
                    }
                }
            }
        }
    }

    failures
}

fn run_validation(fixture: &Fixture) -> (Vec<String>, Result<()>) {
    let mut failures = Vec::new();
    let mut codes = Vec::new();

    let fs = match LocalFileSystem::with_read_only(&fixture.path, true) {
        Ok(fs) => Arc::new(fs),
        Err(e) => {
            return (
                codes,
                Err(anyhow::anyhow!(
                    "cannot open ocfl filesystem '{}': {}",
                    fixture.path.display(),
                    e
                )),
            );
        }
    };

    match OcflObject::load(fs, None, "") {
        Ok(obj) => match obj.validate() {
            Ok(report) => {
                codes = collect_report_codes(&report);
            }
            Err(e) => {
                failures.push(format!("validate operation error: {}", e));
            }
        },
        Err(e) => {
            if fixture.category != Category::Bad {
                failures.push(format!("unexpected load error: {}", e));
            }
        }
    }

    failures.extend(evaluate_diagnostics(fixture, &codes));
    if failures.is_empty() {
        (codes, Ok(()))
    } else {
        (codes, Err(anyhow::anyhow!("{}", failures.join("; "))))
    }
}

fn run_content(fixture: &ContentFixture, manager: &ExtensionManager) -> Result<()> {
    let tmp = tempfile::tempdir().context("cannot create temp dir")?;
    let storage_dir = tmp.path().join("storage");
    fs::create_dir_all(&storage_dir)?;
    let storage_fs = Arc::new(LocalFileSystem::new(&storage_dir)?);

    let sroot = StorageRoot::init(
        storage_fs.clone(),
        "",
        fixture.version,
        None,
        manager.clone(),
    )?;

    let object_id = format!("fixture-{}", fixture.name);
    let mut obj = sroot.create_object(&object_id, DigestAlgorithm::Sha512, None)?;
    let rel_path = obj.path().to_string();

    for ver_name in &fixture.versions {
        let src_dir = fixture.path.join(ver_name);
        let user = User::new(
            "gocfl fixtures".to_string(),
            Some("mailto:fixtures@example.org".to_string()),
        );
        let mut builder = obj.start_version(Some(user), Some(format!("fixture {}", ver_name)));
        builder = builder
            .add_directory(&src_dir, None)
            .with_context(|| format!("phase={}/add-directory", ver_name))?;
        obj.commit_version(builder)
            .with_context(|| format!("phase={}/commit", ver_name))?;
    }

    let obj_fs = Arc::new(LocalFileSystem::with_read_only(
        storage_dir.join(rel_path),
        true,
    )?);
    let loaded = OcflObject::load(obj_fs, None, "").context("phase=reload")?;

    for ver_name in &fixture.versions {
        let dest = tmp.path().join("extract").join(ver_name);
        loaded
            .extract(Some(ver_name), &dest)
            .with_context(|| format!("phase={}/extract", ver_name))?;
    }

    Ok(())
}

fn run_reference(fixture: &ContentFixture) -> (bool, Result<()>) {
    let object_name = if fixture.name == "cf1" {
        "of1"
    } else {
        fixture.name.as_str()
    };

    let mut object_path = None;
    for dir in ["good-objects", "objects"] {
        let candidate = fixture.root_path.join(dir).join(object_name);
        if candidate.is_dir() {
            object_path = Some(candidate);
            break;
        }
    }
    let Some(obj_path) = object_path else {
        return (false, Ok(()));
    };

    let run = || -> Result<()> {
        let tmp = tempfile::tempdir().context("cannot create temp dir")?;
        let obj_fs = Arc::new(LocalFileSystem::with_read_only(&obj_path, true)?);
        let obj = OcflObject::load(obj_fs, None, "").context("phase=reference-load")?;
        let mut version_names: Vec<String> = obj.inventory().versions.keys().cloned().collect();
        version_names.sort();
        for ver_name in version_names {
            let dest = tmp.path().join("extract").join(&ver_name);
            obj.extract(Some(&ver_name), &dest)
                .with_context(|| format!("phase={}/extract", ver_name))?;
        }
        Ok(())
    };

    (true, run())
}

fn escape_markdown_cell(s: &str) -> String {
    s.replace("\r\n", " ")
        .replace('\n', " ")
        .replace('\r', " ")
        .replace('|', "\\|")
        .trim()
        .to_string()
}

fn format_diagnostics_cell(codes: &[String]) -> String {
    codes
        .iter()
        .map(|c| escape_markdown_cell(c))
        .filter(|c| !c.is_empty())
        .map(|c| format!("`{}`", c))
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn format_markdown_report(
    meta: &ReportMeta,
    results: &[TestResult],
    passed: usize,
    failed: usize,
    skipped: usize,
) -> String {
    let mut b = String::new();
    let overall = if failed > 0 { "FAIL" } else { "PASS" };

    b.push_str("# OCFL Fixture Test Report\n\n");
    b.push_str("## Overview\n\n");
    b.push_str("| Property | Value |\n");
    b.push_str("| --- | --- |\n");
    b.push_str(&format!("| Overall status | **{}** |\n", overall));
    b.push_str(&format!(
        "| Generated (UTC) | `{}` |\n",
        meta.generated_at.to_rfc3339_opts(SecondsFormat::Secs, true)
    ));
    b.push_str(&format!(
        "| Source | `{}` |\n",
        escape_markdown_cell(&meta.source)
    ));
    b.push_str(&format!("| Source type | `{}` |\n", meta.source_type));
    b.push_str(&format!("| Platform | `{}` |\n", meta.platform));
    b.push_str(&format!("| Rust version | `{}` |\n", meta.rust_version));
    let content_mode = if meta.skip_content {
        "skipped"
    } else {
        "enabled"
    };
    b.push_str(&format!("| Content tests | {} |\n", content_mode));
    if !meta.filter.is_empty() {
        b.push_str(&format!(
            "| Filter | `{}` |\n",
            escape_markdown_cell(&meta.filter)
        ));
    }
    b.push('\n');

    if meta.windows_warn {
        b.push_str("> **Note:** Tests ran against a local Windows directory. If fixtures were checked out with Git `core.autocrlf=true`, text file checksum mismatches may occur.\n\n");
    }

    b.push_str("## Summary\n\n");
    b.push_str("| Total | Passed | Failed | Skipped |\n");
    b.push_str("| ---: | ---: | ---: | ---: |\n");
    b.push_str(&format!(
        "| {} | {} | {} | {} |\n\n",
        passed + failed + skipped,
        passed,
        failed,
        skipped
    ));

    let mut groups: BTreeMap<String, (usize, usize, usize)> = BTreeMap::new();
    for r in results {
        let key = if r.kind == "validation" {
            match r.version {
                Some(ver) => format!("validation ({}/{})", ver, r.category),
                None => format!("validation ({})", r.category),
            }
        } else {
            match r.version {
                Some(ver) => format!("{} ({})", r.kind, ver),
                None => r.kind.clone(),
            }
        };
        let entry = groups.entry(key).or_default();
        match r.status.as_str() {
            "PASS" => entry.0 += 1,
            "FAIL" => entry.1 += 1,
            "SKIP" => entry.2 += 1,
            _ => {}
        }
    }

    if !groups.is_empty() {
        b.push_str("### Breakdown by Suite\n\n");
        b.push_str("| Suite | Passed | Failed | Skipped |\n");
        b.push_str("| --- | ---: | ---: | ---: |\n");
        for (key, (p, f, s)) in groups {
            b.push_str(&format!(
                "| {} | {} | {} | {} |\n",
                escape_markdown_cell(&key),
                p,
                f,
                s
            ));
        }
        b.push('\n');
    }

    let failures: Vec<&TestResult> = results.iter().filter(|r| r.status == "FAIL").collect();
    if !failures.is_empty() {
        b.push_str("## Failures\n\n");
        b.push_str("| Type | Fixture | Diagnostics | Details |\n");
        b.push_str("| --- | --- | --- | --- |\n");
        for f in failures {
            b.push_str(&format!(
                "| `{}` | `{}` | {} | {} |\n",
                f.kind,
                escape_markdown_cell(&f.label),
                format_diagnostics_cell(&f.diagnostics),
                escape_markdown_cell(&f.detail)
            ));
        }
        b.push('\n');
    }

    b.push_str("## Detailed Results\n\n");
    b.push_str("| Status | Type | Fixture | Diagnostics | Details |\n");
    b.push_str("| --- | --- | --- | --- | --- |\n");
    for r in results {
        b.push_str(&format!(
            "| {} | `{}` | `{}` | {} | {} |\n",
            r.status,
            r.kind,
            escape_markdown_cell(&r.label),
            format_diagnostics_cell(&r.diagnostics),
            escape_markdown_cell(&r.detail)
        ));
    }
    b.push('\n');

    b
}

pub fn write_markdown_report(
    report_path: &Path,
    meta: &ReportMeta,
    results: &[TestResult],
    passed: usize,
    failed: usize,
    skipped: usize,
) -> Result<()> {
    let content = format_markdown_report(meta, results, passed, failed, skipped);
    if let Some(dir) = report_path.parent() {
        if !dir.as_os_str().is_empty() {
            fs::create_dir_all(dir).with_context(|| {
                format!("cannot create report directory '{}'", dir.display())
            })?;
        }
    }
    fs::write(report_path, content)
        .with_context(|| format!("cannot write report file '{}'", report_path.display()))?;
    Ok(())
}

pub fn run_test_command(
    fixture_path: &Path,
    object_filter: Option<&str>,
    skip_content: bool,
    report_md: Option<&Path>,
    manager: &ExtensionManager,
) -> Result<()> {
    let raw = fixture_path.to_string_lossy();
    if raw.starts_with("http://") || raw.starts_with("https://") {
        bail!("HTTP(S) .zip fixture URLs are not supported yet in gocfl-rust; please extract the fixtures locally and pass the directory path");
    }
    if raw.to_ascii_lowercase().ends_with(".zip") {
        bail!(".zip fixture archives are not supported yet in gocfl-rust; please extract the archive and pass the directory path");
    }
    if !fixture_path.exists() {
        bail!("Fixture path does not exist: {}", fixture_path.display());
    }

    let windows_warn = cfg!(windows);
    if windows_warn {
        println!("WARNING: running OCFL fixture tests on Windows. If fixtures were checked out with Git core.autocrlf=true, text file checksums may fail.");
    }

    let plan = discover_plan(fixture_path)
        .with_context(|| format!("cannot discover fixtures in '{}'", fixture_path.display()))?;

    let filter = object_filter.unwrap_or("").trim();
    let mut passed = 0usize;
    let mut failed = 0usize;
    let mut skipped = 0usize;
    let mut results = Vec::new();

    for fixture in &plan.validation {
        let label = fixture.format_label();
        if !filter.is_empty() && fixture.name != filter {
            skipped += 1;
            results.push(TestResult {
                kind: "validation".to_string(),
                version: fixture.version,
                category: fixture.category,
                label,
                status: "SKIP".to_string(),
                diagnostics: Vec::new(),
                detail: format!("filtered out by -p {}", filter),
            });
            continue;
        }
        let (diags, res) = run_validation(fixture);
        match res {
            Ok(()) => {
                println!("PASS [validation] {}", label);
                passed += 1;
                results.push(TestResult {
                    kind: "validation".to_string(),
                    version: fixture.version,
                    category: fixture.category,
                    label,
                    status: "PASS".to_string(),
                    diagnostics: diags,
                    detail: String::new(),
                });
            }
            Err(e) => {
                println!("FAIL [validation] {}: {}", label, e);
                failed += 1;
                results.push(TestResult {
                    kind: "validation".to_string(),
                    version: fixture.version,
                    category: fixture.category,
                    label,
                    status: "FAIL".to_string(),
                    diagnostics: diags,
                    detail: e.to_string(),
                });
            }
        }
    }

    if !skip_content {
        for fixture in &plan.content {
            let label = format!("{}/content/{}", fixture.version, fixture.name);
            if !filter.is_empty() && fixture.name != filter {
                skipped += 1;
                results.push(TestResult {
                    kind: "content/create-and-extract".to_string(),
                    version: Some(fixture.version),
                    category: Category::Good,
                    label,
                    status: "SKIP".to_string(),
                    diagnostics: Vec::new(),
                    detail: format!("filtered out by -p {}", filter),
                });
                continue;
            }
            match run_content(fixture, manager) {
                Ok(()) => {
                    println!("PASS [content/create-and-extract] {}", label);
                    passed += 1;
                    results.push(TestResult {
                        kind: "content/create-and-extract".to_string(),
                        version: Some(fixture.version),
                        category: Category::Good,
                        label: label.clone(),
                        status: "PASS".to_string(),
                        diagnostics: Vec::new(),
                        detail: String::new(),
                    });
                }
                Err(e) => {
                    println!("FAIL [content/create-and-extract] {}: {}", label, e);
                    failed += 1;
                    results.push(TestResult {
                        kind: "content/create-and-extract".to_string(),
                        version: Some(fixture.version),
                        category: Category::Good,
                        label: label.clone(),
                        status: "FAIL".to_string(),
                        diagnostics: Vec::new(),
                        detail: e.to_string(),
                    });
                }
            }

            let (ref_ran, ref_res) = run_reference(fixture);
            if ref_ran {
                match ref_res {
                    Ok(()) => {
                        println!("PASS [content/reference-extract] {}", label);
                        passed += 1;
                        results.push(TestResult {
                            kind: "content/reference-extract".to_string(),
                            version: Some(fixture.version),
                            category: Category::Good,
                            label,
                            status: "PASS".to_string(),
                            diagnostics: Vec::new(),
                            detail: String::new(),
                        });
                    }
                    Err(e) => {
                        println!("FAIL [content/reference-extract] {}: {}", label, e);
                        failed += 1;
                        results.push(TestResult {
                            kind: "content/reference-extract".to_string(),
                            version: Some(fixture.version),
                            category: Category::Good,
                            label,
                            status: "FAIL".to_string(),
                            diagnostics: Vec::new(),
                            detail: e.to_string(),
                        });
                    }
                }
            }
        }
    }

    println!(
        "\nFixture test summary: {} passed, {} failed, {} skipped",
        passed, failed, skipped
    );

    if let Some(report_path) = report_md {
        let meta = ReportMeta {
            generated_at: Utc::now(),
            source: fixture_path.display().to_string(),
            source_type: "directory".to_string(),
            platform: format!("{}/{}", std::env::consts::OS, std::env::consts::ARCH),
            rust_version: option_env!("GOCFL_RUSTC_VERSION")
                .unwrap_or("unknown")
                .to_string(),
            filter: filter.to_string(),
            skip_content,
            windows_warn,
        };
        write_markdown_report(report_path, &meta, &results, passed, failed, skipped)?;
        println!("Markdown report written to {}", report_path.display());
    }

    if failed > 0 {
        bail!(
            "fixture tests failed: {} passed, {} failed, {} skipped",
            passed,
            failed,
            skipped
        );
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_expected_fixture_codes() {
        assert_eq!(
            expected_fixture_codes("E001_E002_bad_name", 'E'),
            vec!["E001", "E002"]
        );
        assert_eq!(expected_fixture_codes("W001_warn", 'W'), vec!["W001"]);
        assert!(expected_fixture_codes("good_object", 'E').is_empty());
    }

    #[test]
    fn test_discover_plan_layouts() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();

        // Wrapper directory (Layout 2b) containing Layout 1
        let wrapper = root.join("fixtures-1.1");
        fs::create_dir_all(wrapper.join("1.1/good-objects/ok_obj")).unwrap();
        fs::create_dir_all(wrapper.join("1.1/bad-objects/E001_bad_obj")).unwrap();
        fs::create_dir_all(wrapper.join("1.1/content/cf1/v1")).unwrap();
        fs::create_dir_all(wrapper.join("1.1/content/cf1/v2")).unwrap();

        let plan = discover_plan(root).unwrap();
        assert_eq!(plan.validation.len(), 2);
        assert_eq!(plan.content.len(), 1);
        assert_eq!(plan.content[0].versions, vec!["v1", "v2"]);
        assert_eq!(plan.validation[0].category, Category::Bad);
        assert_eq!(plan.validation[1].category, Category::Good);
    }

    #[test]
    fn test_evaluate_diagnostics() {
        let bad = Fixture {
            version: Some(OcflVersion::V1_1),
            category: Category::Bad,
            name: "E001_E002_bad".to_string(),
            path: PathBuf::from("bad"),
        };
        assert!(evaluate_diagnostics(&bad, &["E001".to_string(), "E002".to_string()]).is_empty());
        assert_eq!(evaluate_diagnostics(&bad, &["E001".to_string()]).len(), 1);

        let good = Fixture {
            version: Some(OcflVersion::V1_1),
            category: Category::Good,
            name: "ok".to_string(),
            path: PathBuf::from("ok"),
        };
        assert!(evaluate_diagnostics(&good, &["W001".to_string()]).is_empty());
        assert_eq!(evaluate_diagnostics(&good, &["E001".to_string()]).len(), 1);
    }

    #[test]
    fn test_format_markdown_report() {
        let meta = ReportMeta {
            generated_at: DateTime::parse_from_rfc3339("2026-12-26T12:00:00Z")
                .unwrap()
                .with_timezone(&Utc),
            source: "/tmp/fixtures".to_string(),
            source_type: "directory".to_string(),
            platform: "linux/x86_64".to_string(),
            rust_version: "rustc 1.85.0".to_string(),
            filter: String::new(),
            skip_content: false,
            windows_warn: false,
        };
        let results = vec![TestResult {
            kind: "validation".to_string(),
            version: Some(OcflVersion::V1_1),
            category: Category::Good,
            label: "1.1/good/ok_obj".to_string(),
            status: "PASS".to_string(),
            diagnostics: vec![],
            detail: String::new(),
        }];
        let md = format_markdown_report(&meta, &results, 1, 0, 0);
        assert!(md.contains("# OCFL Fixture Test Report"));
        assert!(md.contains("| Overall status | **PASS** |"));
        assert!(md.contains("validation (1.1/good)"));
        assert!(md.contains("`1.1/good/ok_obj`"));
    }
}
