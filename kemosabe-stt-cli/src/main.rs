use anyhow::{anyhow, Result};
use clap::{Parser, Subcommand};
use colored::*;
use serde::{Deserialize, Serialize};
use std::io::{self, Write};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "kemosabe-cli")]
#[command(version = env!("CARGO_PKG_VERSION"))]
#[command(about = "Kemosabe Speech-to-Text CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    #[arg(long, default_value = "http://localhost:9876", global = true)]
    service_url: String,
}

#[derive(Subcommand)]
enum Commands {
    /// Start recording and transcribe
    Record,

    /// Transcribe an audio file
    Transcribe {
        /// Path to audio file (WAV format)
        file: PathBuf,
    },

    /// Check service status
    Status,

    /// Test service connectivity
    Test,

    /// Get service health
    Health,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let client = reqwest::Client::new();

    match cli.command {
        Commands::Record => {
            record_and_transcribe(&cli.service_url, &client).await?;
        }
        Commands::Transcribe { file } => {
            transcribe_file(&cli.service_url, &client, &file).await?;
        }
        Commands::Status => {
            get_status(&cli.service_url, &client).await?;
        }
        Commands::Test => {
            test_service(&cli.service_url, &client).await?;
        }
        Commands::Health => {
            check_health(&cli.service_url, &client).await?;
        }
    }

    Ok(())
}

async fn record_and_transcribe(service_url: &str, client: &reqwest::Client) -> Result<()> {
    println!("{}", "Starting recording session...".cyan());

    // Start recording
    let resp = client
        .post(format!("{}/start_recording", service_url))
        .send()
        .await?;

    if !resp.status().is_success() {
        let error_text = resp.text().await?;
        return Err(anyhow!("Failed to start recording: {}", error_text));
    }

    let data: RecordingResponse = resp.json().await?;
    let session_id = data.session_id;

    println!("{}", "Recording...".green().bold());
    println!("{}", "Press ENTER to stop".yellow());

    // Wait for user input
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    println!("{}", "Stopping recording...".cyan());

    // Stop recording
    let stop_resp = client
        .post(format!("{}/stop_recording", service_url))
        .json(&StopRecordingRequest { session_id })
        .send()
        .await?;

    if !stop_resp.status().is_success() {
        let error_text = stop_resp.text().await?;
        return Err(anyhow!("Failed to stop recording: {}", error_text));
    }

    let result: TranscriptionResponse = stop_resp.json().await?;

    println!();
    println!("{}", "Transcription:".green().bold());
    println!("{}", result.text);
    println!();
    println!(
        "Processing time: {}ms | Model: {}",
        result.processing_time_ms.to_string().cyan(),
        result.model.cyan()
    );

    Ok(())
}

async fn transcribe_file(
    service_url: &str,
    client: &reqwest::Client,
    file_path: &PathBuf,
) -> Result<()> {
    println!("Reading audio file: {}", file_path.display());

    // Read WAV file
    let audio_data = std::fs::read(file_path)?;

    // Encode to base64
    let base64_audio = base64::encode(&audio_data);

    println!("Sending to service for transcription...");

    // Send transcription request
    let resp = client
        .post(format!("{}/transcribe", service_url))
        .json(&TranscribeRequest {
            command: "transcribe_audio".to_string(),
            audio: Some(base64_audio),
            format: Some("wav".to_string()),
            sample_rate: None,
        })
        .send()
        .await?;

    if !resp.status().is_success() {
        let error_text = resp.text().await?;
        return Err(anyhow!("Transcription failed: {}", error_text));
    }

    let result: TranscriptionResponse = resp.json().await?;

    println!();
    println!("{}", "Transcription:".green().bold());
    println!("{}", result.text);
    println!();
    println!(
        "Processing time: {}ms | Model: {}",
        result.processing_time_ms.to_string().cyan(),
        result.model.cyan()
    );

    Ok(())
}

async fn get_status(service_url: &str, client: &reqwest::Client) -> Result<()> {
    let resp = client
        .get(format!("{}/status", service_url))
        .send()
        .await?;

    if !resp.status().is_success() {
        return Err(anyhow!("Failed to get status"));
    }

    let status: StatusResponse = resp.json().await?;

    println!("{}", "Kemosabe STT Service Status".cyan().bold());
    println!("{}", "━".repeat(50).cyan());
    println!("Status:          {}", format_status(&status.status));
    println!("Model Loaded:    {}", format_bool(status.model_loaded));
    println!("Model Name:      {}", status.model_name.cyan());
    println!("Audio Device:    {}", status.audio_device.cyan());
    println!("Version:         {}", status.version.cyan());
    println!(
        "Uptime:          {}",
        format_uptime(status.uptime_seconds).cyan()
    );

    Ok(())
}

async fn test_service(service_url: &str, client: &reqwest::Client) -> Result<()> {
    print!("Testing connection to {}... ", service_url);
    io::stdout().flush()?;

    match client.get(format!("{}/health", service_url)).send().await {
        Ok(resp) if resp.status().is_success() => {
            println!("{}", "✓ Service is running".green());
            Ok(())
        }
        Ok(resp) => {
            println!("{}", "✗ Service responded with error".red());
            Err(anyhow!("Status code: {}", resp.status()))
        }
        Err(e) => {
            println!("{}", "✗ Service is not responding".red());
            Err(anyhow!("Connection error: {}", e))
        }
    }
}

async fn check_health(service_url: &str, client: &reqwest::Client) -> Result<()> {
    let resp = client
        .get(format!("{}/health", service_url))
        .send()
        .await?;

    if !resp.status().is_success() {
        return Err(anyhow!("Health check failed"));
    }

    let health: HealthResponse = resp.json().await?;

    if health.healthy {
        println!("{}", "✓ Service is healthy".green());
    } else {
        println!("{}", "✗ Service is unhealthy".red());
    }

    Ok(())
}

// ========== Response Types ==========

#[derive(Debug, Deserialize)]
struct RecordingResponse {
    session_id: String,
}

#[derive(Debug, Serialize)]
struct StopRecordingRequest {
    session_id: String,
}

#[derive(Debug, Serialize)]
struct TranscribeRequest {
    command: String,
    audio: Option<String>,
    format: Option<String>,
    sample_rate: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct TranscriptionResponse {
    text: String,
    processing_time_ms: u64,
    model: String,
}

#[derive(Debug, Deserialize)]
struct StatusResponse {
    status: String,
    model_loaded: bool,
    model_name: String,
    audio_device: String,
    version: String,
    uptime_seconds: u64,
}

#[derive(Debug, Deserialize)]
struct HealthResponse {
    healthy: bool,
}

// ========== Formatting Helpers ==========

fn format_status(status: &str) -> colored::ColoredString {
    match status {
        "ready" => status.green(),
        "starting" => status.yellow(),
        _ => status.red(),
    }
}

fn format_bool(value: bool) -> colored::ColoredString {
    if value {
        "Yes".green()
    } else {
        "No".red()
    }
}

fn format_uptime(seconds: u64) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let secs = seconds % 60;

    if hours > 0 {
        format!("{}h {}m {}s", hours, minutes, secs)
    } else if minutes > 0 {
        format!("{}m {}s", minutes, secs)
    } else {
        format!("{}s", secs)
    }
}
