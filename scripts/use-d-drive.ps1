# Source this file in PowerShell before running local installs, builds, or tests
# so caches, toolchains, and temp files stay inside D:\PRAGYA\PRAGYA\.local instead of C:.
# Usage: . .\scripts\use-d-drive.ps1

$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$LocalDir = Join-Path $Root ".local"

$Dirs = @(
    $LocalDir,
    (Join-Path $LocalDir "tmp"),
    (Join-Path $LocalDir "npm-cache"),
    (Join-Path $LocalDir "pip-cache"),
    (Join-Path $LocalDir "playwright"),
    (Join-Path $LocalDir "cargo"),
    (Join-Path $LocalDir "rustup")
)

foreach ($d in $Dirs) {
    if (-not (Test-Path $d)) {
        New-Item -ItemType Directory -Path $d -Force | Out-Null
    }
}

$env:CARGO_HOME = Join-Path $LocalDir "cargo"
$env:RUSTUP_HOME = Join-Path $LocalDir "rustup"
$env:npm_config_cache = Join-Path $LocalDir "npm-cache"
$env:PIP_CACHE_DIR = Join-Path $LocalDir "pip-cache"
$env:PLAYWRIGHT_BROWSERS_PATH = Join-Path $LocalDir "playwright"
$env:TEMP = Join-Path $LocalDir "tmp"
$env:TMP = Join-Path $LocalDir "tmp"

Write-Output "Configured session paths on D: (CARGO_HOME=$($env:CARGO_HOME), RUSTUP_HOME=$($env:RUSTUP_HOME), CACHE_ROOT=$LocalDir)"
