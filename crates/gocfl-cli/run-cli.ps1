<#
.SYNOPSIS
    Builds and runs the gocfl Rust CLI.
.DESCRIPTION
    Runs the gocfl-cli Cargo package and passes all arguments to the CLI.
.EXAMPLE
    .\run-cli.ps1 --help
    .\run-cli.ps1 init --root .\my_repo
#>

# Copyright 2026 University Library Basel
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#     http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.

$WorkspaceManifest = Join-Path $PSScriptRoot "..\..\Cargo.toml"

if (-not (Get-Command "cargo" -ErrorAction SilentlyContinue)) {
    Write-Error "Rust Cargo was not found in PATH. Install Rust and ensure cargo is available."
    exit 1
}

& cargo run --manifest-path $WorkspaceManifest --package gocfl-cli -- @args
exit $LASTEXITCODE