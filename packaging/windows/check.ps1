# Проверка установщика: установка, запуск, обновление и удаление.
#
#   & .\packaging\windows\check.ps1
#
# Ставит программу по-настоящему и убирает за собой. Если ReaForge уже
# установлен, ничего не делает.
$ErrorActionPreference = 'Stop'

$root = Split-Path (Split-Path $PSScriptRoot)
$setup = Get-ChildItem (Join-Path $root 'dist') -Filter '*-setup.exe' | Sort-Object LastWriteTime | Select-Object -Last 1
$version = $setup.Name.Split('-')[1]
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{9C4B1C0E-6B0E-4C55-9C0E-5D3F2B7A41E8}_is1'
$folder = Join-Path $env:LOCALAPPDATA 'Programs\ReaForge'
$program = Join-Path $folder 'reaforge.exe'
$shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'ReaForge.lnk'
$settings = Join-Path $env:LOCALAPPDATA 'ReaForge\settings.json'
$data = Join-Path ([IO.Path]::GetTempPath()) "reaforge-setup-$PID"
$silent = '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART'
$script:failed = 0

function Test-Step([string]$name, [bool]$passed) {
  if ($passed) { Write-Host "✓ $name" } else { Write-Host "✗ $name"; $script:failed++ }
}
function Invoke-Setup([string]$path) {
  (Start-Process $path -ArgumentList $silent -Wait -PassThru).ExitCode
}
function Wait-Until([scriptblock]$check) {
  $deadline = (Get-Date).AddSeconds(20)
  while (-not (& $check)) {
    if ((Get-Date) -gt $deadline) { return $false }
    Start-Sleep -Milliseconds 200
  }
  $true
}

if ((Test-Path $key) -or (Test-Path $folder)) {
  Write-Host 'ReaForge уже установлен: проверка его не трогает.'
  exit 1
}
$hadSettings = Test-Path $settings

Test-Step 'установщик отработал' ((Invoke-Setup $setup.FullName) -eq 0)
Test-Step 'программа, руководство и лицензии на месте' (
  -not ('reaforge.exe', 'GUIDE.md', 'GUIDE.ru.md', 'LICENSE.txt', 'LIBRARIES.txt' | Where-Object { -not (Test-Path (Join-Path $folder $_)) }))
Test-Step 'версия в списке программ' ((Get-ItemProperty $key).DisplayVersion -eq $version)
Test-Step 'ярлык в меню «Пуск»' (Test-Path $shortcut)

# Своя папка данных: настройки разработчика проверка не меняет.
$env:REAFORGE_DATA = $data
$window = Start-Process $program -PassThru
$env:REAFORGE_DATA = $null
Test-Step 'окно открылось' (Wait-Until { $window.Refresh(); $window.MainWindowTitle -like '*ReaForge*' })
Test-Step 'движок страниц пишет в папку данных' (Wait-Until { Test-Path (Join-Path $data 'webview') })

$uninstall = Join-Path $folder 'unins000.exe'
Test-Step 'открытая программа не удаляется' (((Invoke-Setup $uninstall) -ne 0) -and (Test-Path $program))
[void]$window.CloseMainWindow()
Test-Step 'окно закрылось' ($window.WaitForExit(10000))

Test-Step 'обновление поверх прежней версии' ((Invoke-Setup $setup.FullName) -eq 0)
Test-Step 'удаление отработало' ((Invoke-Setup $uninstall) -eq 0)
Test-Step 'программа, ярлык и запись удалены' (
  Wait-Until { -not ((Test-Path $folder) -or (Test-Path $shortcut) -or (Test-Path $key)) })
Test-Step 'настройки пользователя остались' ((Test-Path $settings) -eq $hadSettings)

[void](Wait-Until { Remove-Item $data -Recurse -Force -ErrorAction Ignore; -not (Test-Path $data) })
Write-Host "Не прошло: $script:failed"
exit $script:failed
