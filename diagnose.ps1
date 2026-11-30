$ErrorActionPreference = 'SilentlyContinue'

Write-Output "=== DRIVE SPACE ==="
Get-PSDrive C | Select-Object @{n='UsedGB';e={[math]::Round($_.Used/1GB,2)}}, @{n='FreeGB';e={[math]::Round($_.Free/1GB,2)}} | Format-Table -AutoSize

Write-Output "=== TOP-LEVEL FOLDERS ON C: ==="
Get-ChildItem C:\ -Force -Directory | ForEach-Object {
    [PSCustomObject]@{
        Folder = $_.FullName
        SizeGB = [math]::Round(((Get-ChildItem $_.FullName -Recurse -Force -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum)/1GB, 2)
    }
} | Sort-Object SizeGB -Descending | Format-Table -AutoSize

Write-Output "=== USER PROFILE FOLDERS ==="
Get-ChildItem "C:\Users\$env:USERNAME" -Force -Directory | ForEach-Object {
    [PSCustomObject]@{
        Folder = $_.Name
        SizeGB = [math]::Round(((Get-ChildItem $_.FullName -Recurse -Force -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum)/1GB, 2)
    }
} | Sort-Object SizeGB -Descending | Select-Object -First 12 | Format-Table -AutoSize

Write-Output "=== APPDATA\LOCAL (TOP 12) ==="
Get-ChildItem "C:\Users\$env:USERNAME\AppData\Local" -Force -Directory | ForEach-Object {
    [PSCustomObject]@{
        Folder = $_.Name
        SizeGB = [math]::Round(((Get-ChildItem $_.FullName -Recurse -Force -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum)/1GB, 2)
    }
} | Sort-Object SizeGB -Descending | Select-Object -First 12 | Format-Table -AutoSize
