$ErrorActionPreference = "Stop"
Write-Host "========================================================" -ForegroundColor Cyan
Write-Host "    ArrowLang v1.0.0 ? Unified Arrow Engine Installer   " -ForegroundColor Cyan
Write-Host "========================================================" -ForegroundColor Cyan

# 1. Detect all active FileSystem drives (A-Z) & pick the one with most free space
$fsDrives = Get-PSDrive -PSProvider FileSystem | Where-Object { $_.Free -ne $null } | Sort-Object Free -Descending
$driveSummary = $fsDrives | ForEach-Object { "$($_.Name): ($([math]::Round($_.Free/1GB, 1)) GB free)" }
Write-Host ("Detected Drives : " + ($driveSummary -join " | ")) -ForegroundColor Yellow

$bestDrive = if ($fsDrives.Count -gt 0) { $fsDrives[0].Name } else { "C" }
$defaultDir = "$($bestDrive):\ArrowLang"

$inputPath = Read-Host "Enter drive letter (e.g. C, D, E, F...) or custom path [Default: $defaultDir]"
if ([string]::IsNullOrWhiteSpace($inputPath)) {
    $dir = $defaultDir
} elseif ($inputPath.Trim().TrimEnd(':').Length -eq 1 -and $inputPath.Trim().TrimEnd(':') -match '^[a-zA-Z]$') {
    $letter = $inputPath.Trim().TrimEnd(':').ToUpper()
    if (-not (Test-Path "$($letter):\")) {
        Write-Host "[ERROR] Drive $($letter): does not exist on this PC." -ForegroundColor Red
        exit 1
    }
    $dir = "$($letter):\ArrowLang"
} else {
    $dir = $inputPath.Trim()
}

$binDir = Join-Path $dir "bin"
$exePath = Join-Path $binDir "arrow.exe"
New-Item -ItemType Directory -Force -Path $binDir | Out-Null

# 2. Fast-path: Try downloading pre-built binary from GitHub Releases first (2 seconds)
$downloaded = $false
try {
    Write-Host "Checking for pre-built Arrow Engine binary..." -ForegroundColor Cyan
    Invoke-WebRequest -Uri "https://github.com/efaz126084-dev/ArrowLang/releases/latest/download/arrow-windows-x86_64.exe" -OutFile $exePath -UseBasicParsing -TimeoutSec 15
    if ((Test-Path $exePath) -and ((Get-Item $exePath).Length -gt 100000)) {
        $downloaded = $true
        Write-Host "Downloaded pre-built binary instantly!" -ForegroundColor Green
    }
} catch {
    Write-Host "Pre-built binary not found yet; falling back to source build..." -ForegroundColor DarkYellow
}

# 3. Fallback: Build from source if pre-built binary is unavailable
if (-not $downloaded) {
    if (-not (Get-Command git -ErrorAction SilentlyContinue)) {
        Write-Host "[ERROR] Git is required to build from source. Install Git and retry." -ForegroundColor Red; exit 1
    }
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        Write-Host "[ERROR] Rust/Cargo is required to build from source. Install Rust from rustup.rs and retry." -ForegroundColor Red; exit 1
    }
    $srcDir = Join-Path $dir "src_repo"
    if (Test-Path $srcDir) {
        Set-Location $srcDir
        git pull --ff-only
    } else {
        git clone "https://github.com/efaz126084-dev/ArrowLang.git" $srcDir
        Set-Location $srcDir
    }
    Write-Host "Compiling Arrow Engine (Release Mode)..." -ForegroundColor Cyan
    cargo build --release --bin arrow
    Copy-Item "target\release\arrow.exe" $exePath -Force
}

# 4. Cleanly register in User PATH without duplicates
$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
$parts = ($userPath -split ';') | Where-Object { $_ -ne "" -and $_ -ne $binDir }
$newPath = ($parts + $binDir) -join ';'
[Environment]::SetEnvironmentVariable("Path", $newPath, "User")
$env:Path = "$binDir;$env:Path"

# 5. Self-verify installation
Write-Host "`n========================================================" -ForegroundColor Green
Write-Host " SUCCESS! ArrowLang installed at: $binDir" -ForegroundColor Green
& $exePath --version
Write-Host " Open a new terminal and run: arrow --help" -ForegroundColor Green
Write-Host "========================================================" -ForegroundColor Green
