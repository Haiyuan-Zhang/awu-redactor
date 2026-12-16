param(
    [Parameter(Mandatory = $true)][string]$Version,
    [Parameter(Mandatory = $true)][string]$RawRoot,
    [Parameter(Mandatory = $true)][string]$OutDir,
    [string[]]$Architectures = @("x64", "arm64")
)

$ErrorActionPreference = "Stop"
$Version = $Version.TrimStart("v")
$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$Nsi = Join-Path $PSScriptRoot "installer.nsi"
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$OutDir = (Resolve-Path $OutDir).Path
$RawRoot = (Resolve-Path $RawRoot).Path

$MakeNsis = $null
$MakeNsisCommand = Get-Command makensis.exe -ErrorAction SilentlyContinue
if ($MakeNsisCommand) {
    $MakeNsis = $MakeNsisCommand.Source
}
if (-not $MakeNsis) {
    foreach ($candidate in @(
        "C:\ProgramData\chocolatey\bin\makensis.exe",
        "C:\ProgramData\chocolatey\lib\nsis\tools\makensis.exe",
        "C:\Program Files (x86)\NSIS\makensis.exe",
        "C:\Program Files\NSIS\makensis.exe"
    )) {
        if (Test-Path $candidate) {
            $MakeNsis = $candidate
            break
        }
    }
}

foreach ($arch in $Architectures) {
    $src = Join-Path $RawRoot $arch
    if (-not (Test-Path (Join-Path $src "awu-redactor-gui.exe"))) {
        throw "missing staged GUI binary for $arch in $src"
    }

    # Portable zip
    $zipStage = Join-Path $OutDir "zip-stage-$arch"
    $zipApp = Join-Path $zipStage "AwuRedactor"
    Remove-Item -Recurse -Force $zipStage -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Force -Path $zipApp | Out-Null
    Copy-Item (Join-Path $src "*") $zipApp -Recurse -Force
    $zipPath = Join-Path $OutDir "AwuRedactor-$Version-windows-$arch-portable.zip"
    Remove-Item -Force $zipPath -ErrorAction SilentlyContinue
    Compress-Archive -Path $zipApp -DestinationPath $zipPath -CompressionLevel Optimal
    Remove-Item -Recurse -Force $zipStage -ErrorAction SilentlyContinue
    Write-Host "created $zipPath"

    # NSIS installer
    if ($MakeNsis) {
        $setupPath = Join-Path $OutDir "AwuRedactor-$Version-windows-$arch-setup.exe"
        Remove-Item -Force $setupPath -ErrorAction SilentlyContinue
        $defines = @(
            "/DVERSION=$Version",
            "/DARCH=$arch",
            "/DSRC_DIR=$src",
            "/DOUT_FILE=$setupPath"
        )
        & $MakeNsis @defines $Nsi
        if ($LASTEXITCODE -ne 0) {
            throw "makensis failed for $arch (exit code $LASTEXITCODE)"
        }
        if (-not (Test-Path $setupPath)) {
            throw "installer was not produced: $setupPath"
        }
        Write-Host "created $setupPath"
    } else {
        throw "makensis.exe not found; install NSIS before packaging Windows installers"
    }
}
