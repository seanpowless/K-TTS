# Kemosabe STT Service Uninstaller (PowerShell)

#Requires -RunAsAdministrator

$ErrorActionPreference = "Stop"

# Configuration
$SERVICE_NAME = "KemosabeSTT"
$INSTALL_DIR = "C:\Program Files\KemosabeSTT"
$DATA_DIR = "C:\ProgramData\KemosabeSTT"

Write-Host "================================================" -ForegroundColor Cyan
Write-Host "  Kemosabe STT Service Uninstaller" -ForegroundColor Cyan
Write-Host "================================================" -ForegroundColor Cyan
Write-Host ""

# Check if running as administrator
$isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    Write-Host "ERROR: This script must be run as Administrator" -ForegroundColor Red
    exit 1
}

# Stop service
Write-Host "Stopping service..." -ForegroundColor Yellow
$service = Get-Service -Name $SERVICE_NAME -ErrorAction SilentlyContinue
if ($service) {
    if ($service.Status -eq 'Running') {
        Stop-Service -Name $SERVICE_NAME -Force
        Write-Host "  ✓ Service stopped" -ForegroundColor Green
    }

    # Delete service
    Write-Host "Removing service..." -ForegroundColor Yellow
    sc.exe delete $SERVICE_NAME
    if ($LASTEXITCODE -eq 0) {
        Write-Host "  ✓ Service removed" -ForegroundColor Green
    }
} else {
    Write-Host "  Service not found (already removed?)" -ForegroundColor Gray
}

# Remove from PATH
Write-Host "Removing from PATH..." -ForegroundColor Yellow
$currentPath = [Environment]::GetEnvironmentVariable("Path", "Machine")
if ($currentPath -like "*$INSTALL_DIR*") {
    $newPath = ($currentPath -split ';' | Where-Object { $_ -ne $INSTALL_DIR }) -join ';'
    [Environment]::SetEnvironmentVariable("Path", $newPath, "Machine")
    Write-Host "  ✓ Removed from PATH" -ForegroundColor Green
}

# Remove installation directory
Write-Host "Removing installation files..." -ForegroundColor Yellow
if (Test-Path $INSTALL_DIR) {
    Remove-Item -Path $INSTALL_DIR -Recurse -Force
    Write-Host "  ✓ Removed $INSTALL_DIR" -ForegroundColor Green
}

# Ask about data directory
$response = Read-Host "Remove data directory (logs, config)? [y/N]"
if ($response -eq 'y' -or $response -eq 'Y') {
    Write-Host "Removing data directory..." -ForegroundColor Yellow
    if (Test-Path $DATA_DIR) {
        Remove-Item -Path $DATA_DIR -Recurse -Force
        Write-Host "  ✓ Removed $DATA_DIR" -ForegroundColor Green
    }
} else {
    Write-Host "  Keeping data directory: $DATA_DIR" -ForegroundColor Gray
}

Write-Host ""
Write-Host "================================================" -ForegroundColor Cyan
Write-Host "  Uninstallation Complete!" -ForegroundColor Green
Write-Host "================================================" -ForegroundColor Cyan
Write-Host ""
