# Genera y valida los modelos de Sculta del proyecto.
#
# Uso:
#   .\tools\sculta\generate_assets.ps1                      # busca `sculta` en PATH
#   .\tools\sculta\generate_assets.ps1 -ScultaBin C:\ruta\sculta.exe
#
# Por cada .sculta en assets_src/sculta:
#   1. exporta a assets/models/<nombre>.glb con --strict --scene
#   2. inspecciona el GLB con `inspect --json`
#   3. falla si la malla no es watertight o tiene aristas no manifold
#
# Los GLB generados se versionan: el juego no necesita Sculta para compilarse.

param(
    [string]$ScultaBin = $env:SCULTA_BIN,
    [string]$SourceDir = (Join-Path $PSScriptRoot '..\..\assets_src\sculta'),
    [string]$OutputDir = (Join-Path $PSScriptRoot '..\..\assets\models')
)

$ErrorActionPreference = 'Continue'  # los nativos fallan por $LASTEXITCODE, no por stderr

if (-not $ScultaBin) {
    $command = Get-Command sculta -ErrorAction SilentlyContinue
    if (-not $command) {
        throw "No se encontró 'sculta'. Pásalo con -ScultaBin o define SCULTA_BIN."
    }
    $ScultaBin = $command.Source
}

New-Item -ItemType Directory -Force -Path $OutputDir | Out-Null

$sources = Get-ChildItem -Recurse -Filter *.sculta $SourceDir | Sort-Object FullName
if (-not $sources) {
    throw "No hay scripts .sculta en $SourceDir"
}

$results = @()
$failures = 0
foreach ($source in $sources) {
    $name = $source.BaseName
    $output = Join-Path $OutputDir "$name.glb"
    $log = & $ScultaBin eval --strict --scene --out $output $source.FullName 2>&1
    if ($LASTEXITCODE -ne 0) {
        $failures++
        $results += [pscustomobject]@{ Asset = $name; Estado = 'ERROR EVAL'; Detalle = ($log | Select-Object -First 2) -join ' ' }
        continue
    }
    $json = & $ScultaBin inspect --json $output 2>&1 | Out-String
    try {
        $info = $json | ConvertFrom-Json
    } catch {
        $failures++
        $results += [pscustomobject]@{ Asset = $name; Estado = 'ERROR JSON'; Detalle = 'inspect no devolvió JSON' }
        continue
    }
    $invariants = $info.invariants
    $ok = $info.ok -and $invariants.watertight -and ($invariants.non_manifold_edges -eq 0)
    if (-not $ok) { $failures++ }
    $results += [pscustomobject]@{
        Asset      = $name
        Estado     = $(if ($ok) { 'OK' } else { 'INVÁLIDO' })
        Vertices   = $invariants.verts
        Caras      = $invariants.faces
        Genus      = $invariants.genus
        Watertight = $invariants.watertight
        Volumen    = [math]::Round($invariants.volume, 4)
    }
}

$results | Format-Table -AutoSize
if ($failures -gt 0) {
    throw "$failures asset(s) fallaron la validación"
}
Write-Host "Todos los assets son válidos ($($sources.Count) scripts)." -ForegroundColor Green
