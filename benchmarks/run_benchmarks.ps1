# Runs the Lightning benchmarks with the release binary.
# The compiler finds gcc/cc/clang on PATH; no toolchain paths are hardcoded.
param([string]$Arrow = "target\release\arrow.exe")
$ErrorActionPreference = "Stop"

if (-not (Test-Path $Arrow)) {
    cargo build --release --bin arrow
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
}

foreach ($bench in @("loop_bench.arw", "matmul_bench.arw")) {
    Write-Host "== $bench =="
    & $Arrow run (Join-Path $PSScriptRoot $bench)
    if ($LASTEXITCODE -ne 0) { throw "$bench failed with $LASTEXITCODE" }
}
Write-Host "benchmarks ok"
