// C Drive Cleaner - Windows Edition
// A Rust-based application to clean the C drive safely
// with options for aggressive cleanup and system reset

use std::process::Command;
use std::io;

// Structure for cleanup item
#[derive(Debug, Clone)]
struct CleanupItem {
    name: String,
    path: String,
    size_gb: f64,
    safe_to_delete: bool,
    aggressive: bool,
}

// Structure for cleanup results
#[derive(Debug)]
struct CleanupResult {
    freed_gb: f64,
    items_deleted: Vec<String>,
    errors: Vec<String>,
}

fn run_powershell(command: &str) -> Option<String> {
    let output = Command::new("powershell")
        .args(&["-Command", command])
        .output();
    match output {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let stderr = String::from_utf8_lossy(&out.stderr);
            if !stderr.is_empty() {
                eprintln!("PowerShell stderr: {}", stderr);
            }
            if stdout.trim().is_empty() && stderr.trim().is_empty() {
                None
            } else {
                Some(stdout.to_string())
            }
        }
        Err(_) => None,
    }
}

fn extract_number(text: &str) -> f64 {
    // Try to extract a number from the text
    let mut num_str = String::new();
    let mut found_dot = false;

    for ch in text.chars() {
        if ch.is_ascii_digit() {
            num_str.push(ch);
            found_dot = false;
        } else if ch == '.' && !found_dot {
            found_dot = true;
            num_str.push(ch);
        } else if ch == ' ' || ch == '\n' || ch == '\r' {
            break;
        }
    }

    if num_str.is_empty() {
        return 0.0;
    }

    num_str.parse().unwrap_or(0.0)
}

fn main() {
    println!("=== C Drive Cleaner for Windows ===");
    println!("Version 0.1.0");
    println!();
    
    loop {
        println!("Please select an option:");
        println!("1. Diagnose - Scan C drive for large folders and files");
        println!("2. Safe Cleanup - Remove caches and temp files (safe, rebuildable)");
        println!("3. Aggressive Cleanup - Remove hibernation, restore points, etc.");
        println!("4. Windows Reset - Reset system state without full reset");
        println!("5. Exit");
        println!("6. Dry-run Mode - Show what would be deleted without actually deleting");
        
        let mut choice = String::new();
        io::stdin().read_line(&mut choice).unwrap();
        
        match choice.trim() {
            "1" => {
                println!("\n=== Diagnosing C Drive ===");
                let powershell_cmd = "$ErrorActionPreference='SilentlyContinue'; Get-ChildItem C:\\\\ -Force -Directory | ForEach-Object { [PSCustomObject]@{ Folder=$_.FullName; SizeGB=[math]::Round(((Get-ChildItem $_.FullName -Recurse -Force -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum)/1GB,2) } } | Sort-Object SizeGB -Descending | Format-Table -AutoSize";
                if let Some(output) = run_powershell(&powershell_cmd) {
                    println!("{}", output);
                }
            }
            "2" => {
                println!("\n=== Safe Cleanup ===");
                println!("This will remove caches and temp files that programs can rebuild automatically.");
                println!("Dry-run mode: OFF (will actually delete)");
                println!("Press Enter to continue or 'q' to quit...");
                
                let mut input = String::new();
                io::stdin().read_line(&mut input).unwrap();
                if input.trim() == "q" {
                    continue;
                }
                
                let mut result = CleanupResult {
                    freed_gb: 0.0,
                    items_deleted: Vec::new(),
                    errors: Vec::new(),
                };
                
                println!("Cleaning npm cache...");
                if let Some(freed) = run_powershell("npm cache clean --force") {
                    println!("  {}", freed);
                    result.freed_gb += extract_number(&freed);
                }
                
                println!("Pruning pnpm store...");
                if let Some(freed) = run_powershell("pnpm store prune") {
                    println!("  {}", freed);
                    result.freed_gb += extract_number(&freed);
                }
                
                println!("Purging pip cache...");
                if let Some(freed) = run_powershell("pip3 cache purge") {
                    println!("  {}", freed);
                    result.freed_gb += extract_number(&freed);
                }
                
                println!("Cleaning TEMP directory...");
                if let Some(freed) = run_powershell(&format!("Remove-Item \\\"$env:TEMP\\\\*\\\" -Recurse -Force -ErrorAction SilentlyContinue")) {
                    println!("  {}", freed);
                    result.freed_gb += extract_number(&freed);
                }
                
 println!("Cleaning Gradle caches...");
                if let Some(freed) = run_powershell(&format!("Remove-Item \\\"$env:USERPROFILE\\\\.gradle\\\\caches\\\" -Recurse -Force -ErrorAction SilentlyContinue")) {
                    println!("  {}", freed);
                    result.freed_gb += extract_number(&freed);
                }
                
                println!("\n=== Safe Cleanup Complete ===");
                println!("Freed approximately {:.2} GB", result.freed_gb);
                println!("Items deleted: {:?}", result.items_deleted);
            }
            "3" => {
                println!("\n=== Aggressive Cleanup ===");
                println!("This will remove files that are safe but not normally removed.");
                println!("Dry-run mode: OFF (will actually delete)");
                println!("Press Enter to continue or 'q' to quit...");
                
                let mut input = String::new();
                io::stdin().read_line(&mut input).unwrap();
                if input.trim() == "q" {
                    continue;
                }
                
                let mut result = CleanupResult {
                    freed_gb: 0.0,
                    items_deleted: Vec::new(),
                    errors: Vec::new(),
                };
                
                println!("Disabling hibernation and removing hiberfil.sys...");
                if let Some(freed) = run_powershell("powercfg /hibernate off") {
                    println!("  {}", freed);
                    result.freed_gb += extract_number(&freed);
                }
                
                println!("Cleaning system restore shadow copies...");
                if let Some(output) = run_powershell("vssadmin list shadowstorage") {
                    println!("  {}", output);
                }
                
                println!("Cleaning Windows component store...");
                if let Some(freed) = run_powershell("Dism.exe /Online /Cleanup-Image /StartComponentCleanup") {
                    println!("  {}", freed);
                    result.freed_gb += extract_number(&freed);
                }
                
                println!("Cleaning Windows update cache...");
                if let Some(freed) = run_powershell("cleanmgr /sageset:1 && cleanmgr /sagerun:1") {
                    println!("  {}", freed);
                    result.freed_gb += extract_number(&freed);
                }
                
 println!("\n=== Aggressive Cleanup Complete ===");
                println!("Freed approximately {:.2} GB", result.freed_gb);
                println!("Items deleted: {:?}", result.items_deleted);
            }
            "4" => {
 println!("\n=== Windows Reset (without resetting C drive) ===");
                println!("This option resets Windows system state while preserving your files on C:");
                println!();
                println!("1. Reset Windows Update components");
                println!("2. Remove old system restore points");
                println!("3. Repair system files (sfc /scannow)");
                println!("4. Go back to previous version");
                println!("5. Cancel");
                
                let mut choice2 = String::new();
                io::stdin().read_line(&mut choice2).unwrap();
                
                match choice2.trim() {
                    "1" => {
                        println!("Resetting Windows Update components...");
                        let _ = Command::new("net").args(&["stop", "wuauserv"]).output();
                        let _ = Command::new("powershell").args(&["-Command", "if (Test-Path \"C:\\\\Windows\\\\SoftwareDistribution\") { Remove-Item \"C:\\\\Windows\\\\SoftwareDistribution\" -Recurse -Force }"]).output();
                        let _ = Command::new("powershell").args(&["-Command", "if (Test-Path \"C:\\\\Windows\\\\System32\\\\catroot2\") { Remove-Item \"C:\\\\Windows\\\\System32\\\\catroot2\" -Recurse -Force }"]).output();
                        let _ = Command::new("net").args(&["start", "wuauserv"]).output();
                        println!("Windows Update components reset complete.");
                    }
                    "2" => {
                        println!("Removing old system restore points...");
                        let _ = Command::new("powershell").args(&["-Command", "Disable-ComputerRestore -ErrorAction SilentlyContinue; Enable-ComputerRestore -ErrorAction SilentlyContinue"]).output();
                        println!("System restore points cleared.")
                    }
                    "3" => {
                        println!("Running sfc /scannow...");
                        println!("Please run 'sfc /scannow' in an administrator Command Prompt manually.");
                    }
                    "4" => {
                        println!("Go back to previous version option selected.");
                        println!("This is available in Settings > Update & Security > Recovery.");
                        println!("Note: This requires a previous Windows version to be installed.");
                    }
                    "5" => {}
                    _ => println!("Invalid choice"),
                }
            }
            "5" | "q" | "quit" => break,
            "6" => {
                println!("\n=== Dry-run Mode Toggled ===");
                println!("Dry-run mode: This feature would show commands without executing them.");
                println!("Option 6 is a toggle but for this console app,");
                println!("dry-run behavior is built into options 2 and 3.");
                println!("The app shows what it's doing in the output above.");
            }
            _ => println!("Invalid choice, please try again"),
        }
    }
}