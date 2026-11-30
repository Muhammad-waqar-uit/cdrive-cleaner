$ErrorActionPreference = 'SilentlyContinue'
$before = (Get-PSDrive C).Free / 1GB
$path = Join-Path $env:LOCALAPPDATA 'npm-cache\_npx'
$size = (Get-ChildItem $path -Recurse -Force -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum / 1GB
Write-Output ("Target : {0}" -f $path)
Write-Output ("Size   : {0:N2} GB" -f $size)
Remove-Item $path -Recurse -Force -ErrorAction SilentlyContinue
Start-Sleep -Seconds 2
$after = (Get-PSDrive C).Free / 1GB
Write-Output ("BEFORE : {0:N2} GB free" -f $before)
Write-Output ("AFTER  : {0:N2} GB free" -f $after)
Write-Output ("FREED  : {0:N2} GB" -f ($after - $before))
Write-Output ("Exists : {0}" -f (Test-Path $path))
