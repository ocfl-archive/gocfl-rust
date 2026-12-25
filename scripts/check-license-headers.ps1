<#
.SYNOPSIS
    Checks whether all Rust source files contain the Apache 2.0 license header.
.DESCRIPTION
    Scans all .rs files and exits with code 1 if any file is missing the header.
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

$expectedCopyright = "Copyright 2026 University Library Basel"

$rsFiles = Get-ChildItem -Path $RootDir -Filter "*.rs" -Recurse | Where-Object {
    $_.FullName -notmatch '[\\/](target|\.git|\.idea)[\\/]'
}

$missing = @()

foreach ($file in $rsFiles) {
    $rawBytes = [System.IO.File]::ReadAllBytes($file.FullName)
    $content = [System.Text.Encoding]::UTF8.GetString($rawBytes)

    if (-not ($content -match 'Licensed under the Apache License' -and $content.Contains($expectedCopyright))) {
        $missing += $file.FullName.Substring($RootDir.Length + 1)
    }
}

if ($missing.Count -gt 0) {
    Write-Host "The following $($missing.Count) file(s) are missing the license header:" -ForegroundColor Red
    $missing | ForEach-Object { Write-Host " - $_" -ForegroundColor Red }
    exit 1
} else {
    Write-Host "All $($rsFiles.Count) Rust files have valid license headers." -ForegroundColor Green
    exit 0
}
