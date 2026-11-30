# C: Drive Cleanup Playbook (Windows 11)

Everything done in this chat, in order, with the commands, the results from this machine, and the mistakes to avoid. Repeat it any time the drive fills up.

Drive size: about 165 GB total (sizes below are in GB as shown by Windows).

---

## 0. Rules and gotchas (read first)

1. **Use PowerShell as administrator** for everything here. The prompt must start with `PS`. If it shows `C:\Users\khan6>` with no `PS`, you are in Command Prompt and `Remove-Item` will not work.
2. **CMD syntax does not work in PowerShell.** `rd /s /q "%USERPROFILE%\..."` fails there because `rd` is an alias for `Remove-Item`. In PowerShell use `Remove-Item ... -Recurse -Force` and `$env:USERPROFILE` instead of `%USERPROFILE%`.
3. **`pip` can be blocked** by the Device Guard policy (`pip.exe was blocked by your organization`). Use `pip3 cache purge` or `python -m pip ...` instead.
4. **`Measure-Object` has no `-Count` switch.** It returns Count automatically. Use `Measure-Object Length -Sum | Select Count, ...`.
5. **The errors `Measure-Object : The property "Length" cannot be found`** come from empty or locked folders. They are harmless. Use the one-liner in step 1B, which avoids them.
6. **Read-only commands** only list sizes (Get-ChildItem, Measure-Object, vssadmin list, DISM Analyze). **Delete commands** contain `Remove-Item`, `del`, `rd`, `npm cache clean`, `pnpm store prune`, `pip cache purge`. Always know which kind you are running.
7. Close the app first (Android Studio, VS Code, Chrome, emulator) before deleting its cache, or files will be skipped.

---

## 1. Diagnose: find what is using space

### 1A. Built-in report
Settings > System > Storage > Show more categories. Click "Temporary files" to see what is safe to clear.

### 1B. Biggest top-level folders on C: (one-liner, read-only)
```powershell
Get-ChildItem C:\ -Force -Directory -ErrorAction SilentlyContinue | ForEach-Object { [PSCustomObject]@{ Folder=$_.FullName; SizeGB=[math]::Round(((Get-ChildItem $_.FullName -Recurse -Force -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum)/1GB,2) } } | Sort-Object SizeGB -Descending | Format-Table -AutoSize
```
Silence all errors by adding this at the start: `$ErrorActionPreference='SilentlyContinue';`

**Result on this PC:**

| Folder | GB |
|---|---|
| C:\Users | 77.29 |
| C:\Windows | 47.69 |
| C:\Program Files | 17.61 |
| C:\Program Files (x86) | 7.49 |
| C:\ProgramData | 6.03 |
| C:\AMD | 0.2 |

### 1C. Drill into your user folder (read-only)
```powershell
Get-ChildItem C:\Users\$env:USERNAME -Force -Directory -ErrorAction SilentlyContinue | ForEach-Object { [PSCustomObject]@{ Folder=$_.FullName; SizeGB=[math]::Round(((Get-ChildItem $_.FullName -Recurse -Force -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum)/1GB,2) } } | Sort-Object SizeGB -Descending | Format-Table -AutoSize
```
**Result:** AppData 50.3, Desktop 14.65, .android 6.25, .gradle 2.81, .cache 0.98, .vscode 0.61, rest small.

### 1D. Drill into AppData\Local (read-only)
```powershell
Get-ChildItem C:\Users\$env:USERNAME\AppData\Local -Force -Directory -ErrorAction SilentlyContinue | ForEach-Object { [PSCustomObject]@{ Folder=$_.FullName; SizeGB=[math]::Round(((Get-ChildItem $_.FullName -Recurse -Force -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum)/1GB,2) } } | Sort-Object SizeGB -Descending | Select-Object -First 15 | Format-Table -AutoSize
```
**Result:** Google 10.3, Programs 7.29, Android 4.41, npm-cache 4.35, Roblox 2.99, pip 2.52, pnpm 2.49, NVIDIA 1.83, Ollama 1.82, nvm 1.54, ms-playwright 1.24, Temp 1.23.

### 1E. Files in the C:\ root (pagefile, swapfile, hiberfil)
```powershell
Get-ChildItem C:\ -Force -File -ErrorAction SilentlyContinue | Select Name, @{n='SizeGB';e={[math]::Round($_.Length/1GB,2)}}
```
**Result:** pagefile.sys 10.51 GB, swapfile.sys 0.02 GB. No hiberfil.sys (hibernation already off). Leave the pagefile alone.

### 1F. System Restore / shadow copies
```powershell
vssadmin list shadowstorage
```
**Result:** "No items found", so restore points use no space.

### 1G. Biggest individual files anywhere (read-only, slow)
```powershell
Get-ChildItem C:\ -Recurse -Force -ErrorAction SilentlyContinue -File | Sort-Object Length -Descending | Select-Object -First 30 FullName, @{n='SizeGB';e={[math]::Round($_.Length/1GB,2)}}
```

### 1H. Windows component store (read-only analysis)
```powershell
Dism.exe /Online /Cleanup-Image /AnalyzeComponentStore
```

### 1I. Roaming folder (read-only)
```powershell
Get-ChildItem "$env:APPDATA" -Force -Directory | ForEach-Object { [PSCustomObject]@{ Folder=$_.FullName; SizeGB=[math]::Round(((Get-ChildItem $_.FullName -Recurse -Force -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum)/1GB,2) } } | Sort-Object SizeGB -Descending | Select-Object -First 10 | Format-Table -AutoSize
```
**Result:** all small (Code 0.76, discord 0.28, Freebuff 0.19). Nothing to clean here.

### GUI tools
- **WizTree**: very fast, reads the NTFS table directly. Run as administrator.
- **WinDirStat**: treemap view.

---

## 2. Clear safe developer caches (rebuild themselves)

Run in **PowerShell**:

```powershell
npm cache clean --force
```
```powershell
pnpm store prune
```
```powershell
pip3 cache purge
```
```powershell
Remove-Item "$env:TEMP\*" -Recurse -Force -ErrorAction SilentlyContinue
```
```powershell
Remove-Item "$env:USERPROFILE\.gradle\caches" -Recurse -Force -ErrorAction SilentlyContinue
```

Command Prompt versions of the last two (only if you are in CMD):
```cmd
del /f /s /q "%TEMP%\*" 2>nul & for /d %i in ("%TEMP%\*") do rd /s /q "%i" 2>nul
rd /s /q "%USERPROFILE%\.gradle\caches"
```

**Freed:** npm about 4.3 GB, pnpm 0.74 GB, pip 2.7 GB, gradle about 2.8 GB, temp about 1.2 GB. Gradle caches download again on the next Android build.

Check space:
```powershell
Get-PSDrive C | Select Used, Free
```
After this step: about 21.5 GB free.

---

## 3. Desktop project folder (`karachi router`)

Find the biggest files on the Desktop (read-only):
```powershell
Get-ChildItem "$env:USERPROFILE\Desktop" -Recurse -Force -File -ErrorAction SilentlyContinue | Sort-Object Length -Descending | Select-Object -First 15 FullName, @{n='SizeGB';e={[math]::Round($_.Length/1GB,2)}}
```

### 3A. Leftover git temp files (`.git\objects\..\tmp_obj_*`)
These are half-written objects from an interrupted git operation. Safe to delete. Make sure no git command or VS Code sync is running.

Count and size first (read-only):
```powershell
Get-ChildItem "$env:USERPROFILE\Desktop\karachi router\.git" -Recurse -Force -File -Filter "tmp_obj_*" | Measure-Object Length -Sum | Select Count, @{n='SizeGB';e={[math]::Round($_.Sum/1GB,2)}}
```
Delete:
```powershell
Get-ChildItem "$env:USERPROFILE\Desktop\karachi router\.git" -Recurse -Force -File -Filter "tmp_obj_*" | Remove-Item -Force
```
Verify the repo is healthy:
```powershell
cd "$env:USERPROFILE\Desktop\karachi router"; git fsck --no-dangling; git count-objects -vH
```
**Result:** 11 files, 3.73 GB freed. `git fsck` printed no errors, repo size is only 15 MiB.

### 3B. The finetune folder
Breakdown (read-only):
```powershell
Get-ChildItem "$env:USERPROFILE\Desktop\karachi router\finetune" -Force | ForEach-Object { [PSCustomObject]@{ Name=$_.Name; SizeGB=[math]::Round(((Get-ChildItem $_.FullName -Recurse -Force -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum)/1GB,2) } } | Sort-Object SizeGB -Descending | Format-Table -AutoSize
```
**Result:** venv 4.95, onnx-repo 0.97, merged 0.93, _jstest 0.45, karachi-q4_k_m.gguf 0.37, llama-src 0.23.

### 3C. Delete the venv (save the package list first)
```powershell
cd "$env:USERPROFILE\Desktop\karachi router\finetune"; .\venv\Scripts\python.exe -m pip freeze > requirements.txt; Get-Content requirements.txt | Measure-Object -Line
```
Only continue if the line count is above 0 (it was 69). Then:
```powershell
Remove-Item "$env:USERPROFILE\Desktop\karachi router\finetune\venv" -Recurse -Force
```
**Freed:** about 5 GB.

Rebuild later:
```powershell
python -m venv venv
.\venv\Scripts\python.exe -m pip install -r requirements.txt
```
For the torch CUDA build you may need to install torch separately from its CUDA index first.

### 3D. Keep these
`onnx-repo`, `merged` and the `.gguf` are your training outputs (about 2.3 GB). Do not delete unless they are backed up (Hugging Face or another drive). Moving them to another drive is the safe option. `_jstest` and `llama-src` are candidates after checking what they hold.

After steps 2 and 3: about 30 GB free.

---

## 4. Chrome (`AppData\Local\Google\Chrome`, 9.25 GB)

Breakdown of the Default profile (read-only):
```powershell
Get-ChildItem "$env:LOCALAPPDATA\Google\Chrome\User Data\Default" -Force -Directory | ForEach-Object { [PSCustomObject]@{ Folder=$_.Name; SizeGB=[math]::Round(((Get-ChildItem $_.FullName -Recurse -Force -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum)/1GB,2) } } | Sort-Object SizeGB -Descending | Select-Object -First 8 | Format-Table -AutoSize
```
Top level of Chrome data (read-only):
```powershell
Get-ChildItem "$env:LOCALAPPDATA\Google\Chrome\User Data" -Force -Directory | ForEach-Object { [PSCustomObject]@{ Folder=$_.Name; SizeGB=[math]::Round(((Get-ChildItem $_.FullName -Recurse -Force -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum)/1GB,2) } } | Sort-Object SizeGB -Descending | Select-Object -First 10 | Format-Table -AutoSize
```
**Result:** OptGuideOnDeviceModel 3.98, Default 1.55, Profile 1 1.23, Profile 4 0.9, others small.

- **OptGuideOnDeviceModel (3.98 GB)** is Gemini Nano, Chrome's on-device AI model. It powers "Help me write", tab organizer, scam detection and the built-in AI APIs. Deleting it is harmless, but **you decided to keep it**, so nothing was done.
  - If you ever want it gone: close Chrome, then
    ```powershell
    Stop-Process -Name chrome -Force -ErrorAction SilentlyContinue; Remove-Item "$env:LOCALAPPDATA\Google\Chrome\User Data\OptGuideOnDeviceModel" -Recurse -Force
    ```
    and stop it coming back at `chrome://flags/#optimization-guide-on-device-model` (set to Disabled).
- **Do not delete** the profile folders (`Default`, `Profile 1` to `5`). They hold logins, extensions and bookmarks.
- Safe small win: `chrome://settings/clearBrowserData`, tick only "Cached images and files".

---

## 5. Android emulator (`.android\avd`, 6.24 GB)

Only one device exists (`Medium_Phone`), so it is kept. Find the big files (read-only):
```powershell
Get-ChildItem "$env:USERPROFILE\.android\avd" -Recurse -Force -File -ErrorAction SilentlyContinue | Sort-Object Length -Descending | Select-Object -First 8 FullName, @{n='SizeGB';e={[math]::Round($_.Length/1GB,2)}}
```
**Result:** `snapshots\default_boot\ram.img` is 4 GB. That is the saved Quick Boot RAM state, not your device. The real storage is `userdata-qemu.img.qcow2` (1.55 GB) and stays.

Delete the snapshot (close the emulator first). Installed apps and data are untouched, the next start is just a cold boot:
```powershell
Remove-Item "$env:USERPROFILE\.android\avd\Medium_Phone.avd\snapshots" -Recurse -Force
```
**Frees about 4 GB.** *(Status in this chat: command given, not yet confirmed as run.)*

Stop it coming back: Android Studio > Device Manager > pencil icon on Medium_Phone > Show Advanced Settings > Boot option > **Cold boot**.

---

## 6. Optional extra cleanup

| Item | Size | What to do |
|---|---|---|
| Roblox | 2.99 GB | Uninstall if you do not play |
| nvm | 1.54 GB | `nvm list`, then `nvm uninstall <version>` for old Node versions |
| ms-playwright | 1.24 GB | `npx playwright uninstall --all` if unused |
| Local\Programs | 7.29 GB | Settings > Apps > Installed apps, sort by size, uninstall unused |
| Android SDK system images | part of 4.41 GB | SDK Manager > SDK Platforms > Show Package Details, remove unused Android versions |
| Windows component store | a few GB | `Dism.exe /Online /Cleanup-Image /StartComponentCleanup` |
| Disk Cleanup | varies | Run `cleanmgr`, click "Clean up system files", tick Windows Update Cleanup |

---

## 7. Results summary

| Stage | Free space |
|---|---|
| After cache cleanup (step 2) | about 21.5 GB |
| After git temp files + venv (step 3) | about 30 GB |
| After Android snapshot (step 5), expected | about 34 GB |

Biggest wins in order: venv about 5 GB, Android snapshot about 4 GB, npm cache 4.3 GB, git temp files 3.73 GB, pip 2.7 GB, gradle 2.8 GB.

---

## 8. Never delete

- `pagefile.sys`, `swapfile.sys`, `C:\Windows` contents by hand
- Chrome profile folders (`Default`, `Profile N`)
- Your model outputs (`onnx-repo`, `merged`, `.gguf`) unless backed up
- Anything under `System Volume Information` or `Recovery`
- The Android emulator's `userdata-qemu.img.qcow2`

---

## 9. Quick repeat routine (copy and paste)

Run in an admin PowerShell, close Android Studio, VS Code and the emulator first.

```powershell
# 1. See current space
Get-PSDrive C | Select Used, Free

# 2. Clear safe caches
npm cache clean --force
pnpm store prune
pip3 cache purge
Remove-Item "$env:TEMP\*" -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item "$env:USERPROFILE\.gradle\caches" -Recurse -Force -ErrorAction SilentlyContinue

# 3. Remove android emulator snapshot
Remove-Item "$env:USERPROFILE\.android\avd\Medium_Phone.avd\snapshots" -Recurse -Force -ErrorAction SilentlyContinue

# 4. Remove git temp files in a repo (edit the path)
Get-ChildItem "$env:USERPROFILE\Desktop\karachi router\.git" -Recurse -Force -File -Filter "tmp_obj_*" | Remove-Item -Force

# 5. See space again
Get-PSDrive C | Select Used, Free
```

If space is still low, rerun the diagnose commands in step 1B and 1C to find the new biggest folder.

---

## 10. Related idea

The Rust low-RAM disk monitor idea (scan, known space hogs, alerts, growth tracking) is in `disk-space-rust-idea.md`.
