# Compila Finny y lo deja en `dist`, listo para usar, y en `Finny.zip`, listo para compartir.
# Al actualizar conserva finny.toml, el nombre, la posición y la mascota elegida. Las mascotas van dentro del .exe.
$ErrorActionPreference = 'Stop'
$dist = "$PSScriptRoot\dist"

if (Get-Process finny -ErrorAction SilentlyContinue | Where-Object Path -eq "$dist\finny.exe") {
    Write-Host 'Finny está abierto desde dist. Ciérralo desde la bandeja y vuelve a intentarlo.'
    exit 1
}

Push-Location $PSScriptRoot
try { cargo build --release } finally { Pop-Location }
if ($LASTEXITCODE -ne 0) { exit 1 }

New-Item -ItemType Directory -Force $dist | Out-Null
Copy-Item "$PSScriptRoot\target\release\finny.exe" $dist -Force
if (-not (Test-Path "$dist\finny.toml")) { Copy-Item "$PSScriptRoot\finny.toml" $dist }

# El ZIP sale de los originales, no de `dist`: así no lleva tu nombre ni tus ajustes.
$files = "$PSScriptRoot\target\release\finny.exe", "$PSScriptRoot\finny.toml"
Compress-Archive $files "$PSScriptRoot\Finny.zip" -Force
Write-Host "Listo: $dist\finny.exe y $PSScriptRoot\Finny.zip"
