# Installs the Lightning compiler on Windows.
# Requires: Rust (cargo) and a C compiler (gcc, cc, or clang) on PATH.
param(
    [string]$Repo = "https://github.com/lightning/lightning.git",
    [ValidateSet("Release", "Debug")]
    [string]$Configuration = "Release"
)
$ErrorActionPreference = "Stop"

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw "cargo not found. Install Rust from https://rustup.rs first."
}
$cc = @("gcc", "cc", "clang") | Where-Object { Get-Command $_ -ErrorAction SilentlyContinue } | Select-Object -First 1
if (-not $cc) {
    throw "no C compiler found. Install MinGW-w64 GCC or LLVM clang and put it on PATH."
}
Write-Host "C compiler: $cc"

$dest = Join-Path $env:LOCALAPPDATA "Programs\Lightning"
New-Item -ItemType Directory -Force -Path $dest | Out-Null

$tmp = Join-Path $env:TEMP "lightning-install"
if (Test-Path $tmp) { Remove-Item -Recurse -Force $tmp }
git clone --depth 1 $Repo $tmp
Push-Location $tmp
try {
    if ($Configuration -eq "Release") {
        cargo build --release --bin lightning
        if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
        Copy-Item "target\release\lightning.exe" (Join-Path $dest "lightning.exe") -Force
    } else {
        cargo build --bin lightning
        if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
        Copy-Item "target\debug\lightning.exe" (Join-Path $dest "lightning.exe") -Force
    }
    # Runtime headers ship next to the binary so `arrow run` can find them.
    Copy-Item -Recurse -Force "src" (Join-Path $dest "src")
} finally {
    Pop-Location
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}

$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
if (($userPath -split ";") -notcontains $dest) {
    [Environment]::SetEnvironmentVariable("Path", "$userPath;$dest", "User")
    $env:Path = "$env:Path;$dest"
}
lightning --version
Write-Host "installed to $dest"
