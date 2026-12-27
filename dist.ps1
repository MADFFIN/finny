# Compila Finny y lo deja en `dist`, listo para usar, y en `Finny.zip` y `Finny-Setup.exe`, listos para compartir.
# Al actualizar conserva finny.toml, el nombre, la posición y la mascota elegida. Las mascotas van dentro del .exe.
$ErrorActionPreference = 'Stop'
$dist = "$PSScriptRoot\dist"

if (Get-Process finny -ErrorAction SilentlyContinue | Where-Object Path -eq "$dist\finny.exe") {
    Write-Host 'Finny está abierto desde dist. Ciérralo desde la bandeja y vuelve a intentarlo.'
    exit 1
}

# Sin esto el .exe lleva dentro rutas con tu nombre de usuario de Windows.
$private = "target.x86_64-pc-windows-msvc.rustflags=['--remap-path-prefix=$env:USERPROFILE=~']"
Push-Location $PSScriptRoot
try { cargo build --release --config $private } finally { Pop-Location }
if ($LASTEXITCODE -ne 0) { exit 1 }

New-Item -ItemType Directory -Force $dist | Out-Null
Copy-Item "$PSScriptRoot\target\release\finny.exe" $dist -Force
if (-not (Test-Path "$dist\finny.toml")) { Copy-Item "$PSScriptRoot\finny.toml" $dist }

# El ZIP sale de los originales, no de `dist`: así no lleva tu nombre ni tus ajustes.
$files = "$PSScriptRoot\target\release\finny.exe", "$PSScriptRoot\finny.toml", "$PSScriptRoot\LICENSE", "$PSScriptRoot\LICENCIAS-DE-TERCEROS.txt"
Compress-Archive $files "$PSScriptRoot\Finny.zip" -Force

# Sirve el NSIS que descarga Tauri o uno instalado aparte.
$makensis = "$env:LOCALAPPDATA\tauri\NSIS\makensis.exe", "${env:ProgramFiles(x86)}\NSIS\makensis.exe" | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $makensis) { Write-Host 'Falta NSIS para crear el instalador: https://nsis.sourceforge.io'; exit 1 }
$version = (Get-Item "$PSScriptRoot\target\release\finny.exe").VersionInfo.FileVersion
& $makensis /V2 /WX "/DVERSION=$version" "$PSScriptRoot\installer.nsi"
if ($LASTEXITCODE -ne 0) { exit 1 }
Write-Host "Listo: $dist\finny.exe, Finny.zip y Finny-Setup.exe $version"
