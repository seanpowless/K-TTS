# Kemosabe STT Service Installer (PowerShell)
# Alternative to NSIS installer for quick development/testing

#Requires -RunAsAdministrator

$ErrorActionPreference = "Stop"

# Configuration
$SERVICE_NAME = "KemosabeSTT"
$DISPLAY_NAME = "Kemosabe STT Speech Service"
$DESCRIPTION = "Provides speech-to-text transcription via HTTP API using Parakeet V2 model"
$INSTALL_DIR = "C:\Program Files\KemosabeSTT"
$DATA_DIR = "C:\ProgramData\KemosabeSTT"
$BIN_PATH = "$INSTALL_DIR\kemosabe-stt.exe"

Write-Host "================================================" -ForegroundColor Cyan
Write-Host "  Kemosabe STT Service Installer" -ForegroundColor Cyan
Write-Host "================================================" -ForegroundColor Cyan
Write-Host ""

# Check if running as administrator
$isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    Write-Host "ERROR: This script must be run as Administrator" -ForegroundColor Red
    exit 1
}

# Check if service already exists
$existingService = Get-Service -Name $SERVICE_NAME -ErrorAction SilentlyContinue
if ($existingService) {
    Write-Host "Service already exists. Stopping and removing..." -ForegroundColor Yellow

    if ($existingService.Status -eq 'Running') {
        Stop-Service -Name $SERVICE_NAME -Force
        Start-Sleep -Seconds 2
    }

    sc.exe delete $SERVICE_NAME
    Start-Sleep -Seconds 1
}

# Create installation directory
Write-Host "Creating installation directory: $INSTALL_DIR" -ForegroundColor Green
New-Item -ItemType Directory -Path $INSTALL_DIR -Force | Out-Null

# Create data directories
Write-Host "Creating data directories: $DATA_DIR" -ForegroundColor Green
New-Item -ItemType Directory -Path $DATA_DIR -Force | Out-Null
New-Item -ItemType Directory -Path "$DATA_DIR\logs" -Force | Out-Null
New-Item -ItemType Directory -Path "$DATA_DIR\models" -Force | Out-Null

# Copy executables
Write-Host "Copying executables..." -ForegroundColor Green
$sourceDir = Split-Path -Parent $PSScriptRoot
$releaseBin = "$sourceDir\target\release\kemosabe-stt.exe"
$releaseCli = "$sourceDir\target\release\kemosabe-cli.exe"

if (Test-Path $releaseBin) {
    Copy-Item $releaseBin -Destination $INSTALL_DIR -Force
    Write-Host "  ✓ Copied kemosabe-stt.exe" -ForegroundColor Green
} else {
    Write-Host "  ✗ kemosabe-stt.exe not found at $releaseBin" -ForegroundColor Red
    Write-Host "    Please build the project first: cargo build --release" -ForegroundColor Yellow
    exit 1
}

if (Test-Path $releaseCli) {
    Copy-Item $releaseCli -Destination $INSTALL_DIR -Force
    Write-Host "  ✓ Copied kemosabe-cli.exe" -ForegroundColor Green
}

# Create default config
Write-Host "Creating default configuration..." -ForegroundColor Green
$configPath = "$DATA_DIR\config.json"
$config = @{
    server = @{
        host = "127.0.0.1"
        port = 9876
        enable_cors = $false
        max_concurrent_requests = 4
    }
    model = @{
        name = "parakeet-v2-int8"
        path = "$DATA_DIR\models\parakeet-tdt-0.6b-v2-int8"
        load_on_startup = $true
    }
    audio = @{
        sample_rate = 16000
        channels = 1
        device = "default"
        vad_threshold = 0.5
        silence_duration_ms = 1500
        pre_speech_buffer_ms = 300
        post_speech_buffer_ms = 300
    }
    logging = @{
        level = "info"
        log_to_file = $true
        log_file = "$DATA_DIR\logs\kemosabe-stt.log"
        log_to_event_log = $false
    }
} | ConvertTo-Json -Depth 10

Set-Content -Path $configPath -Value $config -Force
Write-Host "  ✓ Created config.json" -ForegroundColor Green

# Install Windows Service
Write-Host "Installing Windows Service..." -ForegroundColor Green
$serviceBinPath = "`"$BIN_PATH`" --service"

$createResult = sc.exe create $SERVICE_NAME binPath= $serviceBinPath start= auto DisplayName= $DISPLAY_NAME
if ($LASTEXITCODE -ne 0) {
    Write-Host "  ✗ Failed to create service" -ForegroundColor Red
    exit 1
}
Write-Host "  ✓ Service created" -ForegroundColor Green

# Set service description
sc.exe description $SERVICE_NAME $DESCRIPTION | Out-Null

# Add to PATH (optional)
$currentPath = [Environment]::GetEnvironmentVariable("Path", "Machine")
if ($currentPath -notlike "*$INSTALL_DIR*") {
    Write-Host "Adding to system PATH..." -ForegroundColor Green
    [Environment]::SetEnvironmentVariable("Path", "$currentPath;$INSTALL_DIR", "Machine")
    Write-Host "  ✓ Added to PATH" -ForegroundColor Green
}

# Start the service
Write-Host "Starting service..." -ForegroundColor Green
$startResult = sc.exe start $SERVICE_NAME
if ($LASTEXITCODE -eq 0) {
    Write-Host "  ✓ Service started successfully" -ForegroundColor Green
} else {
    Write-Host "  ✗ Service failed to start (you can start it manually later)" -ForegroundColor Yellow
}

Write-Host ""
Write-Host "================================================" -ForegroundColor Cyan
Write-Host "  Installation Complete!" -ForegroundColor Green
Write-Host "================================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Service Information:" -ForegroundColor White
Write-Host "  Name:        $SERVICE_NAME" -ForegroundColor Gray
Write-Host "  Status:      Running" -ForegroundColor Gray
Write-Host "  Endpoint:    http://localhost:9876" -ForegroundColor Gray
Write-Host ""
Write-Host "Installed Files:" -ForegroundColor White
Write-Host "  Executables: $INSTALL_DIR" -ForegroundColor Gray
Write-Host "  Data:        $DATA_DIR" -ForegroundColor Gray
Write-Host "  Config:      $configPath" -ForegroundColor Gray
Write-Host ""
Write-Host "Next Steps:" -ForegroundColor White
Write-Host "  1. Download Parakeet V2 model to: $DATA_DIR\models\" -ForegroundColor Gray
Write-Host "  2. Test the service: kemosabe-cli test" -ForegroundColor Gray
Write-Host "  3. Check status: kemosabe-cli status" -ForegroundColor Gray
Write-Host "  4. Install browser extension from: $sourceDir\browser-extension" -ForegroundColor Gray
Write-Host ""
Write-Host "Management Commands:" -ForegroundColor White
Write-Host "  Start:   sc start $SERVICE_NAME" -ForegroundColor Gray
Write-Host "  Stop:    sc stop $SERVICE_NAME" -ForegroundColor Gray
Write-Host "  Status:  sc query $SERVICE_NAME" -ForegroundColor Gray
Write-Host ""
