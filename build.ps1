$ErrorActionPreference = "Stop"
Push-Location $PSScriptRoot
try {
    $assets = Join-Path $PSScriptRoot "assets"
    $rcFile = Join-Path $assets "AutumnBar.rc"
    $icoFile = Join-Path $assets "AutumnBar.ico"
    $resFile = Join-Path $assets "AutumnBar.res"

    $programFilesX86 = [Environment]::GetFolderPath("ProgramFilesX86")
    $vswhere = Join-Path $programFilesX86 "Microsoft Visual Studio\Installer\vswhere.exe"
    if (-not (Test-Path $vswhere)) {
        throw "Visual Studio Installer vswhere.exe was not found; install the Visual C++ Build Tools."
    }
    $vsInstall = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    if (-not $vsInstall) {
        throw "A Visual Studio installation with the x64 C++ build tools was not found."
    }
    $vcvars = Join-Path $vsInstall "VC\Auxiliary\Build\vcvars64.bat"
    if (-not (Test-Path $vcvars)) {
        throw "The x64 Visual Studio developer environment script was not found: $vcvars"
    }
    if (-not (Test-Path $rcFile) -or -not (Test-Path $icoFile)) {
        throw "AutumnBar version-resource inputs are missing."
    }

    $rcCommand = 'call "' + $vcvars + '" >nul && rc /nologo /fo"' + $resFile + '" "' + $rcFile + '"'
    cmd.exe /d /s /c $rcCommand
    if ($LASTEXITCODE -ne 0) {
        throw "Windows resource compilation failed with exit code $LASTEXITCODE."
    }

    $previousRustFlags = $env:RUSTFLAGS
    try {
        $env:RUSTFLAGS = "-C target-feature=+crt-static"
        & cargo build --release --locked --offline --bin AutumnBar
        $buildCode = $LASTEXITCODE
    } finally {
        $env:RUSTFLAGS = $previousRustFlags
    }
    if ($buildCode -ne 0) {
        throw "Cargo release build failed with exit code $buildCode."
    }

    $built = Join-Path $PSScriptRoot "target\release\AutumnBar.exe"
    $out = Join-Path $PSScriptRoot "AutumnBar.exe"
    $old = Join-Path $PSScriptRoot "AutumnBar.old.exe"
    $legacyOut = Join-Path $PSScriptRoot "AutumnDeck.exe"
    $legacyWatchdog = Join-Path $PSScriptRoot "AutumnWatchdog.exe"

    foreach ($pname in @("AutumnBar", "AutumnDeck", "AutumnTaskbar")) {
        $running = Get-Process -Name $pname -ErrorAction SilentlyContinue
        if ($running) {
            $quitExe = if ($pname -eq "AutumnDeck") { $legacyOut } else { $out }
            if (Test-Path $quitExe) {
                try { & $quitExe --quit 2>$null } catch {}
            }
            for ($w = 0; $w -lt 40; $w++) {
                Start-Sleep -Milliseconds 100
                if (-not (Get-Process -Name $pname -ErrorAction SilentlyContinue)) { break }
            }
            $remaining = Get-Process -Name $pname -ErrorAction SilentlyContinue
            if ($remaining) {
                $remaining | Stop-Process -Force -ErrorAction SilentlyContinue
                Start-Sleep -Milliseconds 200
            }
        }
    }

    if (-not (Test-Path $built)) {
        throw "Expected release executable was not produced: $built"
    }

    if (Test-Path $old) { Remove-Item $old -Force }
    if (Test-Path $out) { Move-Item -Path $out -Destination $old -Force }
    try {
        Copy-Item -Path $built -Destination $out -Force
        if (Test-Path $old) { Remove-Item $old -Force }
    } catch {
        if ((Test-Path $old) -and -not (Test-Path $out)) {
            Move-Item -Path $old -Destination $out -Force
        }
        throw
    }

    if (Test-Path $legacyOut) { Remove-Item $legacyOut -Force -ErrorAction SilentlyContinue }
    if (Test-Path $legacyWatchdog) { Remove-Item $legacyWatchdog -Force -ErrorAction SilentlyContinue }

    $item = Get-Item $out
    $versionInfo = $item.VersionInfo
    if ($versionInfo.ProductName -ne "AutumnBar" -or $versionInfo.OriginalFilename -ne "AutumnBar.exe") {
        throw "The built executable is missing the expected AutumnBar version resource."
    }
    Write-Host "BUILD_OK file=$($item.Name) size=$($item.Length)"
    Get-FileHash $out -Algorithm SHA256
} finally {
    Pop-Location
}
