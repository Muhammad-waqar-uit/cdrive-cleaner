$ErrorActionPreference = 'SilentlyContinue'
$ProgressPreference = 'SilentlyContinue'

function Get-Free {
    (Get-PSDrive C).Free / 1GB
}

$before = Get-Free
Write-Output ("BEFORE: {0:N2} GB free" -f $before)
Write-Output ""

$steps = @(
    @{ Name = 'npm cache';        Probe = "$env:LOCALAPPDATA\npm-cache" },
    @{ Name = 'pnpm store';       Probe = "$env:LOCALAPPDATA\pnpm\store" },
    @{ Name = 'pip cache';        Probe = "$env:LOCALAPPDATA\pip" },
    @{ Name = '.gradle\caches';   Probe = "$env:USERPROFILE\.gradle\caches" },
    @{ Name = 'TEMP';             Probe = $env:TEMP }
)

foreach ($s in $steps) {
    $size = 0
    if (Test-Path $s.Probe) {
        $size = (Get-ChildItem $s.Probe -Recurse -Force -File -ErrorAction SilentlyContinue |
                 Measure-Object Length -Sum).Sum
    }
    Write-Output ("{0,-16} before: {1,8:N2} GB" -f $s.Name, ($size / 1GB))
}

Write-Output ""
Write-Output "--- running cleanups ---"

Write-Output "npm cache clean --force"
$out = & npm cache clean --force 2>&1
$out | Select-Object -Last 2 | ForEach-Object { Write-Output "  $_" }

Write-Output "pnpm store prune"
$out = & pnpm store prune 2>&1
$out | Select-Object -Last 2 | ForEach-Object { Write-Output "  $_" }

Write-Output "pip3 cache purge"
$out = & pip3 cache purge 2>&1
$out | Select-Object -Last 2 | ForEach-Object { Write-Output "  $_" }

Write-Output "Removing .gradle\caches"
Remove-Item "$env:USERPROFILE\.gradle\caches" -Recurse -Force -ErrorAction SilentlyContinue

Write-Output "Removing TEMP contents"
Remove-Item "$env:TEMP\*" -Recurse -Force -ErrorAction SilentlyContinue

Start-Sleep -Seconds 2

$after = Get-Free
Write-Output ""
Write-Output ("AFTER : {0:N2} GB free" -f $after)
Write-Output ("FREED : {0:N2} GB" -f ($after - $before))

Write-Output ""
Write-Output "--- after-state of each cache ---"
foreach ($s in $steps) {
    $size = 0
    if (Test-Path $s.Probe) {
        $size = (Get-ChildItem $s.Probe -Recurse -Force -File -ErrorAction SilentlyContinue |
                 Measure-Object Length -Sum).Sum
    }
    Write-Output ("{0,-16} after : {1,8:N2} GB" -f $s.Name, ($size / 1GB))
}
