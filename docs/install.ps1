Write-Host "========================================================" -ForegroundColor Cyan
Write-Host "       ArrowLang v1.0.0 Compiler & CLI Setup" -ForegroundColor Cyan
Write-Host "========================================================" -ForegroundColor Cyan
$dir = Read-Host "Enter install path (e.g. C:\ArrowLang, D:\ArrowLang, E:\ArrowLang) [Default: C:\ArrowLang]"
if ([string]::IsNullOrWhiteSpace($dir)) { $dir = "C:\ArrowLang" }
New-Item -ItemType Directory -Force -Path "$dir\bin" | Out-Null
Set-Location $dir
if (-not (Test-Path "src_repo")) { git clone https://github.com/efaz126084-dev/ArrowLang.git src_repo }
Set-Location src_repo
cargo build --release --bin arrow
Copy-Item "target\release\arrow.exe" "$dir\bin\arrow.exe" -Force
$p = [Environment]::GetEnvironmentVariable("Path", "User")
if ($p -notlike "*$dir\bin*") { [Environment]::SetEnvironmentVariable("Path", "$p;$dir\bin", "User") }
Write-Host "SUCCESS! Installed at $dir\bin ? Open a new terminal and run: arrow --version" -ForegroundColor Green
