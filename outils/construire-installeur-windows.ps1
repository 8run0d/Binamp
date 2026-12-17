# Construit l'installeur autonome Windows `Binamp-Setup.exe` (CRT statique, zéro dépendance DLL).
# Usage : powershell -ExecutionPolicy Bypass -File outils\construire-installeur-windows.ps1 [-Sortie chemin]
param(
    [string]$Sortie = ""
)

$ErrorActionPreference = 'Stop'
$Racine = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$Manifeste = Join-Path $Racine 'Cargo.toml'

if (-not $env:CARGO_TARGET_DIR) {
    $env:CARGO_TARGET_DIR = Join-Path $Racine 'target-dist'
}
$env:RUSTFLAGS = '-C target-feature=+crt-static -C control-flow-guard'

Write-Host '1/2 Compilation autonome de binamp.exe (+crt-static)...'
& cargo build --release --manifest-path $Manifeste -p binamp
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$Payload = Join-Path $env:CARGO_TARGET_DIR 'release\binamp.exe'
$env:BINAMP_PAYLOAD_EXE = $Payload

Write-Host '2/2 Compilation de Binamp-Setup.exe (compression payload + icône + manifeste)...'
& cargo build --release --manifest-path $Manifeste -p binamp-installeur
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$Setup = Join-Path $env:CARGO_TARGET_DIR 'release\Binamp-Setup.exe'
if ($Sortie -ne '') {
    $Parent = Split-Path -Parent $Sortie
    if ($Parent -and -not (Test-Path $Parent)) {
        New-Item -ItemType Directory -Path $Parent | Out-Null
    }
    Copy-Item -Force $Setup $Sortie
    $Setup = $Sortie
}

$Info = Get-Item $Setup
Write-Host ("Installeur prêt : {0} ({1:N2} Mo)" -f $Info.FullName, ($Info.Length / 1MB))
