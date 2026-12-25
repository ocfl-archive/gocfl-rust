<#
.SYNOPSIS
    Applies the standard Apache 2.0 license header and copyright notice to all Rust source files.
.DESCRIPTION
    Scans the repository for all .rs files (excluding target/ and hidden directories)
    and ensures the clean Apache 2.0 license header is present.
#>

[CmdletBinding()]
param(
    [string]$RootDir = ""
)

if (-not $RootDir) {
    if ($PSScriptRoot) {
        $RootDir = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
    } else {
        $RootDir = (Get-Location).Path
    }
}

$header = @"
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

"@

# Normalize header to LF line endings
$headerLf = $header -replace "`r`n", "`n"
$utf8NoBom = New-Object System.Text.UTF8Encoding($false)

$rsFiles = Get-ChildItem -Path $RootDir -Filter "*.rs" -Recurse | Where-Object {
    $_.FullName -notmatch '[\\/](target|\.git|\.idea)[\\/]'
}

$updatedCount = 0

foreach ($file in $rsFiles) {
    $rawBytes = [System.IO.File]::ReadAllBytes($file.FullName)
    $content = [System.Text.Encoding]::UTF8.GetString($rawBytes)
    
    # Strip any existing leading license header block if present
    if ($content -match '^\/\*[\s\S]*?Licensed under the Apache License[\s\S]*?\*\/\r?\n*') {
        $content = $content -replace '^\/\*[\s\S]*?Licensed under the Apache License[\s\S]*?\*\/\r?\n*', ''
    }

    $contentLf = $content -replace "`r`n", "`n"
    # Ensure there are no extra leading newlines
    $contentLf = $contentLf.TrimStart("`r`n")
    
    $newContent = $headerLf + $contentLf
    $newBytes = $utf8NoBom.GetBytes($newContent)

    [System.IO.File]::WriteAllBytes($file.FullName, $newBytes)
    $updatedCount++
}

Write-Host "`nLicense header application completed." -ForegroundColor Cyan
Write-Host "Processed files: $updatedCount" -ForegroundColor Green
