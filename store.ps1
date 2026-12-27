# Crea `Finny.msix`, el paquete para la Microsoft Store, con el .exe que deja dist.ps1.
# No va firmado: lo firma Microsoft al publicarlo.
$ErrorActionPreference = 'Stop'
$exe = "$PSScriptRoot\target\release\finny.exe"
$kit = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\makeappx.exe" | Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1
if (-not $kit) { Write-Host 'Falta el SDK de Windows, que trae makeappx.exe.'; exit 1 }

# La tienda no admite versiones que empiecen por 0: la 0.8.0 va como 1.8.0.0 y la 1.0.0 irá como 2.0.0.0.
$v = [version](Get-Item $exe).VersionInfo.FileVersion
$version = "$($v.Major + 1).$($v.Minor).$($v.Build).0"

$dir = "$PSScriptRoot\target\store"
if (Test-Path $dir) { Remove-Item $dir -Recurse -Force }
New-Item -ItemType Directory $dir | Out-Null
Copy-Item $exe, "$PSScriptRoot\finny.toml", "$PSScriptRoot\LICENCIAS-DE-TERCEROS.txt" $dir
Copy-Item "$PSScriptRoot\LICENSE" "$dir\LICENSE.txt"
Copy-Item "$PSScriptRoot\store\Assets" $dir -Recurse
$xml = [IO.File]::ReadAllText("$PSScriptRoot\store\AppxManifest.xml")
[IO.File]::WriteAllText("$dir\AppxManifest.xml", $xml.Replace('@VERSION@', $version))

# El índice de los iconos: sin él, Windows no encuentra los de cada tamaño.
$makepri = "$($kit.DirectoryName)\makepri.exe"
$config = "$PSScriptRoot\target\priconfig.xml"
& $makepri createconfig /cf $config /dq en-US /o | Out-Null
if ($LASTEXITCODE -ne 0) { exit 1 }
# Todos los tamaños en un solo índice; por defecto aparta los grandes para otro paquete.
$pri = [xml][IO.File]::ReadAllText($config)
$null = $pri.resources.RemoveChild($pri.resources.SelectSingleNode('packaging'))
$pri.Save($config)
& $makepri new /pr $dir /cf $config /mn "$dir\AppxManifest.xml" /of "$dir\resources.pri" /o | Out-Null
if ($LASTEXITCODE -ne 0) { exit 1 }
& $kit.FullName pack /d $dir /p "$PSScriptRoot\Finny.msix" /o | Out-Null
if ($LASTEXITCODE -ne 0) { Write-Host 'makeappx ha rechazado el paquete.'; exit 1 }
Write-Host "Listo: Finny.msix $version"
