# Bennerdo Browser Windows Build Script
$ErrorActionPreference = "Stop"

Write-Host "Starting release build for Bennerdo Browser..." -ForegroundColor Cyan

# 1. Build the Rust app in release mode
Write-Host "Running cargo build --release..."
cargo build --release

# 2. Check if build was successful
if ($LASTEXITCODE -ne 0) {
    Write-Host "Build failed with exit code $LASTEXITCODE" -ForegroundColor Red
    exit $LASTEXITCODE
}

# 3. Create dist output directory
$DistDir = "dist"
if (-Not (Test-Path $DistDir)) {
    New-Item -ItemType Directory -Path $DistDir | Out-Null
}

# 4. Copy the executable
$TargetExe = "target\release\bennerdo-browser.exe"
$DestExe = "$DistDir\bennerdo-browser.exe"

Copy-Item $TargetExe -Destination $DestExe -Force

Write-Host "Build successful! Executable is located at $DestExe" -ForegroundColor Green
Write-Host "Done."
