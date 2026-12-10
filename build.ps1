Push-Location $PSScriptRoot
try {
    $vcvars = "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat"
    foreach ($rcBase in @("AutumnDeck", "AutumnWatchdog")) {
        $rcFile = Join-Path $PSScriptRoot "assets\$rcBase.rc"
        $icoFile = Join-Path $PSScriptRoot "assets\AutumnDeck.ico"
        $resFile = Join-Path $PSScriptRoot "assets\$rcBase.res"
        $needRes = (Test-Path $rcFile) -and (Test-Path $icoFile) -and (
            (-not (Test-Path $resFile)) -or
            ((Get-Item $rcFile).LastWriteTime -gt (Get-Item $resFile).LastWriteTime) -or
            ((Get-Item $icoFile).LastWriteTime -gt (Get-Item $resFile).LastWriteTime)
        )
        if ($needRes -and (Test-Path $vcvars)) {
            cmd /c "call `"$vcvars`" >nul && rc /nologo /fo`"$resFile`" `"$rcFile`""
        }
    }

    $ErrorActionPreference = "Continue"
    & cargo build --release --offline 2>&1 | ForEach-Object { "$_" }
    $buildCode = $LASTEXITCODE
    $ErrorActionPreference = "Stop"
    if ($buildCode -ne 0) {
        exit $buildCode
    }

    $built = Join-Path $PSScriptRoot "target\release\AutumnDeck.exe"
    $out = Join-Path $PSScriptRoot "AutumnDeck.exe"
    $old = Join-Path $PSScriptRoot "AutumnDeck.old.exe"
    $wdBuilt = Join-Path $PSScriptRoot "target\release\AutumnWatchdog.exe"
    $wdOut = Join-Path $PSScriptRoot "AutumnWatchdog.exe"
    $wdOld = Join-Path $PSScriptRoot "AutumnWatchdog.old.exe"

    foreach ($pname in @("AutumnDeck", "AutumnTaskbar", "AutumnWatchdog")) {
        $proc = Get-Process $pname -ErrorAction SilentlyContinue
        if ($proc -and ($pname -ne "AutumnWatchdog") -and (Test-Path $out)) {
            try { & $out --quit 2>$null } catch {}
            for ($w = 0; $w -lt 25; $w++) {
                Start-Sleep -Milliseconds 120
                if (-not (Get-Process $pname -ErrorAction SilentlyContinue)) { break }
            }
        }
        if (Get-Process $pname -ErrorAction SilentlyContinue) {
            Get-Process $pname -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
            Start-Sleep -Milliseconds 150
            if (($pname -ne "AutumnWatchdog") -and (Test-Path $out)) {
                try { & $out --restore 2>$null } catch {}
            }
        }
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

    Write-Host "BUILD_OK size=$((Get-Item $out).Length)"
} finally {
    Pop-Location
}
