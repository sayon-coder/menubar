$ErrorActionPreference = "Stop"
Push-Location $PSScriptRoot
try {
    # Prefer Cargo from the standard per-user Rust installation when it is not already on PATH.
    if (-not (Get-Command cargo.exe -ErrorAction SilentlyContinue)) {
        $cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
        if (Test-Path $cargoBin) {
            $env:PATH = "$cargoBin;$env:PATH"
        }
    }
    if (-not (Get-Command cargo.exe -ErrorAction SilentlyContinue)) {
        throw "Cargo was not found. Install the Rust MSVC toolchain or add %USERPROFILE%\.cargo\bin to PATH."
    }

    # Locate the Windows SDK resource compiler without hard-coding a Visual Studio edition.
    $rcCommand = Get-Command rc.exe -ErrorAction SilentlyContinue
    $rcPath = if ($rcCommand) { $rcCommand.Source } else { $null }
    if (-not $rcPath) {
        $pf86 = [Environment]::GetEnvironmentVariable("ProgramFiles(x86)")
        if ($pf86) {
            $kitsRoot = Join-Path $pf86 "Windows Kits\10"
            $binRoot = Join-Path $kitsRoot "bin"
            $includeRoot = Join-Path $kitsRoot "Include"
            if (Test-Path $binRoot) {
                $rcFile = Get-ChildItem -Path $binRoot -Filter rc.exe -Recurse -ErrorAction SilentlyContinue |
                    Where-Object { $_.FullName -match "\\x64\\rc\.exe$" } |
                    Sort-Object -Property FullName -Descending |
                    Select-Object -First 1
                if ($rcFile) { $rcPath = $rcFile.FullName }
            }
            $winver = if (Test-Path $includeRoot) {
                Get-ChildItem -Path $includeRoot -Filter winver.h -Recurse -ErrorAction SilentlyContinue |
                    Where-Object { $_.FullName -match "\\um\\winver\.h$" } |
                    Sort-Object -Property FullName -Descending |
                    Select-Object -First 1
            } else { $null }
            $um = if ($winver) { Split-Path $winver.FullName -Parent } else { $null }
            $versionRoot = if ($um) { Split-Path $um -Parent } else { $null }
            $shared = if ($versionRoot) { Join-Path $versionRoot "shared" } else { $null }
            $ucrt = if ($versionRoot) { Join-Path $versionRoot "ucrt" } else { $null }
        }
    }

    foreach ($rcBase in @("AutumnBar", "AutumnWatchdog")) {
        $rcFile = Join-Path $PSScriptRoot "assets\$rcBase.rc"
        $resFile = Join-Path $PSScriptRoot "assets\$rcBase.res"
        if ($rcPath -and (Test-Path $rcFile)) {
            & $rcPath /nologo /I $um /I $shared /I $ucrt /fo $resFile $rcFile
            if ($LASTEXITCODE -ne 0) {
                throw "Resource compilation failed for $rcBase.rc (exit $LASTEXITCODE)."
            }
        } else {
            if (Test-Path $resFile) { Remove-Item $resFile -Force }
            Write-Warning "rc.exe not found; building $rcBase without an embedded version resource."
        }
    }

    $ErrorActionPreference = "Continue"
    & cargo build --release --offline --locked 2>&1 | ForEach-Object { "$_" }
    $buildCode = $LASTEXITCODE
    $ErrorActionPreference = "Stop"
    if ($buildCode -ne 0) {
        exit $buildCode
    }

    $built = Join-Path $PSScriptRoot "target\release\AutumnBar.exe"
    $out = Join-Path $PSScriptRoot "AutumnBar.exe"
    $old = Join-Path $PSScriptRoot "AutumnBar.old.exe"
    $wdBuilt = Join-Path $PSScriptRoot "target\release\AutumnWatchdog.exe"
    $wdOut = Join-Path $PSScriptRoot "AutumnWatchdog.exe"
    $wdOld = Join-Path $PSScriptRoot "AutumnWatchdog.old.exe"

    if (-not (Test-Path $built)) {
        throw "The release build completed without producing target\release\AutumnBar.exe."
    }

    # Retire current and legacy app processes before replacing the executable.
    foreach ($pname in @("AutumnBar", "AutumnDeck", "AutumnTaskbar")) {
        $procs = Get-Process -Name $pname -ErrorAction SilentlyContinue
        foreach ($proc in $procs) {
            if (Test-Path $out) {
                try { & $out --quit 2>$null } catch {}
                for ($w = 0; $w -lt 30; $w++) {
                    Start-Sleep -Milliseconds 100
                    if (-not (Get-Process -Id $proc.Id -ErrorAction SilentlyContinue)) { break }
                }
            }
            if (Get-Process -Id $proc.Id -ErrorAction SilentlyContinue) {
                $runningExe = $proc.Path
                if ($runningExe -and (Test-Path $runningExe)) {
                    try { & $runningExe --restore 2>$null } catch {}
                }
                Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
            }
        }
    }

    # Allow any compatibility watchdog launched by an older build to finish recovery.
    for ($w = 0; $w -lt 30; $w++) {
        if (-not (Get-Process -Name "AutumnWatchdog" -ErrorAction SilentlyContinue)) { break }
        Start-Sleep -Milliseconds 100
    }

    if (Test-Path $old) { Remove-Item $old -Force -ErrorAction SilentlyContinue }
    if (Test-Path $out) { Move-Item -Path $out -Destination $old -Force }
    Copy-Item -Path $built -Destination $out -Force
    Remove-Item $old -Force -ErrorAction SilentlyContinue

    if (Test-Path $wdBuilt) {
        if (Test-Path $wdOld) { Remove-Item $wdOld -Force -ErrorAction SilentlyContinue }
        if (Test-Path $wdOut) { Move-Item -Path $wdOut -Destination $wdOld -Force }
        Copy-Item -Path $wdBuilt -Destination $wdOut -Force
        Remove-Item $wdOld -Force -ErrorAction SilentlyContinue
    }

    Write-Host "BUILD_OK path=$out size=$((Get-Item $out).Length)"
} finally {
    Pop-Location
}
