# Builds the IBN-5100-A WebAssembly bundle and packages an itch.io HTML5 .zip
$ErrorActionPreference = "Stop"

Push-Location $PSScriptRoot
try {
    Write-Host "Building ibn5100a-web (wasm32-unknown-unknown --release)..." -ForegroundColor Cyan
    cargo build --target wasm32-unknown-unknown --release

    $wasmSrc = "target\wasm32-unknown-unknown\release\ibn5100a_web.wasm"
    Copy-Item $wasmSrc "dist\ibn5100a.wasm" -Force

    $zipOut = "ibn-5100-a-itch-web.zip"
    if (Test-Path $zipOut) { Remove-Item $zipOut -Force }
    Compress-Archive -Path "dist\index.html", "dist\ibn5100a.wasm" -DestinationPath $zipOut

    $wasmSize = (Get-Item "dist\ibn5100a.wasm").Length
    $zipSize = (Get-Item $zipOut).Length
    Write-Host "Done!" -ForegroundColor Green
    Write-Host ("  WASM: dist\ibn5100a.wasm ({0:N1} KB)" -f ($wasmSize / 1KB))
    Write-Host ("  ZIP:  $zipOut ({0:N1} KB) — ready to upload to itch.io (HTML5)!" -f ($zipSize / 1KB))
} finally {
    Pop-Location
}
