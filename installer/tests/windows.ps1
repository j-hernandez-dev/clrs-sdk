# Instala CLRS SDK de verdad, lo usa y lo quita. Cambia el PATH y las aplicaciones del equipo: es para GitHub, o para un equipo de prueba.
#
# Uso: windows.ps1 <instalador>
param([Parameter(Mandatory)][string]$Installer)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$registry = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\CLRS SDK'
$folder = Join-Path $env:LOCALAPPDATA 'Programs\CLRS SDK'

function Assert-That([bool]$Condition, [string]$What) {
    if (-not $Condition) { throw "Falla: $What" }
    Write-Host "✓ $What"
}

# Tal como está guardado, sin sustituir las variables que use.
function Read-Path {
    (Get-Item 'HKCU:\Environment').GetValue('Path', $null, 'DoNotExpandEnvironmentNames')
}

function Invoke-Program([string]$Program, [string[]]$Options) {
    (Start-Process -FilePath $Program -ArgumentList $Options -Wait -PassThru).ExitCode
}

$before = Read-Path
$package = (Resolve-Path $Installer).Path

Assert-That (-not (Test-Path $folder)) 'no hay ninguna instalación anterior'
Assert-That ((Invoke-Program $package '--silencioso') -eq 0) 'se instala'
Assert-That ((Get-ItemProperty $registry).InstallLocation -eq $folder) 'aparece en las aplicaciones instaladas'
Assert-That ((Read-Path) -like "*$folder\bin*") 'la orden está en el PATH'

# Como en una terminal que se abre después.
$env:Path = [Environment]::GetEnvironmentVariable('Path', 'Machine') + ';' + [Environment]::GetEnvironmentVariable('Path', 'User')
$workspace = New-Item -ItemType Directory (Join-Path ([IO.Path]::GetTempPath()) "clrs-sdk-trial-$PID")
Push-Location $workspace
Assert-That ((Get-Command clrs).Source -eq "$folder\bin\clrs.exe") 'la terminal encuentra clrs'
[IO.File]::WriteAllText("$workspace\doble.clrs", "x = 0`nleer x`nescribir `"Doble:`", x * 2`n")
Assert-That ((('21' | clrs doble.clrs) -join "`n") -match 'Doble: 42') 'ejecuta un programa'
clrs exportar doble.clrs | Out-Null
Assert-That (('21' | .\doble.exe) -eq '> Doble: 42') 'exporta un ejecutable, que funciona'

# Un editor puede estar usando clrs al actualizar.
$editor = Start-Process -FilePath "$folder\bin\clrs.exe" -ArgumentList 'lsp' -PassThru -WindowStyle Hidden
Assert-That ((Invoke-Program $package '--silencioso') -eq 0) 'se vuelve a instalar con clrs en uso'
Assert-That ((clrs --version) -match '^clrs ') 'sigue funcionando'
Assert-That (((Read-Path) -split ';' | Where-Object { $_ -eq "$folder\bin" }).Count -eq 1) 'no se repite en el PATH'
Assert-That ((Invoke-Program $package @('--silencioso', '--otra')) -eq 2) 'una opción que no existe se dice sin preguntar nada'

$removal = (Get-ItemProperty $registry).QuietUninstallString
Assert-That ($removal -match '^"(.+)" (.+)$') 'Windows sabe cómo quitarlo'
Assert-That ((Invoke-Program $Matches[1] $Matches[2]) -eq 0) 'se quita'
Assert-That (-not (Test-Path $folder)) 'no queda su carpeta'
Assert-That (-not (Test-Path $registry)) 'no queda en las aplicaciones instaladas'
Assert-That ((Read-Path) -ceq $before) 'el PATH queda como estaba'
Assert-That (('21' | .\doble.exe) -eq '> Doble: 42') 'lo exportado sigue funcionando sin él'

if (-not $editor.HasExited) { $editor.Kill() }
Pop-Location
Remove-Item -Recurse -Force $workspace
