param([switch]$SkipBuild)

$ErrorActionPreference = "Stop"
Push-Location $PSScriptRoot
try {
    if (-not $SkipBuild) {
        & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot "build.ps1")
        if ($LASTEXITCODE -ne 0) { throw "build.ps1 failed: $LASTEXITCODE" }
    }

    $version = "2.2.1"
    $dist = Join-Path $PSScriptRoot "dist"
    $stage = Join-Path $dist "portable_stage"
    New-Item -ItemType Directory -Path $dist -Force | Out-Null

    $required = @("AutumnDeck.exe", "AutumnWatchdog.exe", "AutumnXamlTap.dll", "assets\AutumnDeck.ico")
    foreach ($item in $required) {
        if (-not (Test-Path (Join-Path $PSScriptRoot $item) -PathType Leaf)) {
            throw "Required build output is missing: $item"
        }
    }

    if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
    New-Item -ItemType Directory -Path $stage -Force | Out-Null
    Copy-Item (Join-Path $PSScriptRoot "AutumnDeck.exe") $stage
    Copy-Item (Join-Path $PSScriptRoot "AutumnWatchdog.exe") $stage
    Copy-Item (Join-Path $PSScriptRoot "AutumnXamlTap.dll") $stage
    Copy-Item (Join-Path $PSScriptRoot "assets\AutumnDeck.ico") $stage
    Copy-Item (Join-Path $PSScriptRoot "LICENSE") $stage
    Copy-Item (Join-Path $PSScriptRoot "PRIVACY.md") $stage
    @"
AutumnBar Portable Mode
Keep this file beside AutumnDeck.exe. Configuration is stored in the local Data folder.
"@ | Set-Content -Path (Join-Path $stage "portable.txt") -Encoding UTF8

    $zip = Join-Path $dist "AutumnBar-$version-Portable.zip"
    if (Test-Path $zip) { Remove-Item $zip -Force }
    Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $zip -CompressionLevel Optimal
    Remove-Item $stage -Recurse -Force

    $iscc = Get-Command iscc -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source
    if (-not $iscc) {
        $roots = @(
            (Join-Path $env:ProgramFiles "Inno Setup*"),
            (Join-Path ([Environment]::GetFolderPath("ProgramFilesX86")) "Inno Setup*"),
            (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup*")
        )
        $iscc = Get-ChildItem $roots -Filter "ISCC.exe" -Recurse -ErrorAction SilentlyContinue |
            Select-Object -First 1 -ExpandProperty FullName
    }
    if ($iscc) {
        & $iscc (Join-Path $PSScriptRoot "installer\AutumnDeck.iss")
        if ($LASTEXITCODE -ne 0) { throw "Inno Setup failed: $LASTEXITCODE" }
    } else {
        Write-Warning "Inno Setup not found; portable ZIP created and installer skipped."
    }

    Write-Host "PACKAGE_OK"
    Write-Host "Portable: $zip ($((Get-Item $zip).Length) bytes)"
} finally {
    Pop-Location
}
