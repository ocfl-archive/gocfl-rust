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
use std::process::Command;

fn run_cmd(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn main() {
    if let Some(rustc) = run_cmd("rustc", &["--version"]) {
        println!("cargo:rustc-env=GOCFL_RUSTC_VERSION={}", rustc);
    }

    if let Some(rev) = run_cmd("git", &["rev-parse", "HEAD"]) {
        println!("cargo:rustc-env=GOCFL_VCS_REVISION={}", rev);
    }
    if let Some(time) = run_cmd("git", &["log", "-1", "--format=%cI"]) {
        println!("cargo:rustc-env=GOCFL_VCS_TIME={}", time);
    }
    if let Some(status) = Command::new("git")
        .args(["status", "--porcelain"])
        .output()
        .ok()
        .filter(|o| o.status.success())
    {
        let modified = !String::from_utf8_lossy(&status.stdout).trim().is_empty();
        println!(
            "cargo:rustc-env=GOCFL_VCS_MODIFIED={}",
            if modified { "true" } else { "false" }
        );
    }

    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=../../Cargo.toml");
    println!("cargo:rerun-if-changed=../../.git/HEAD");
}
