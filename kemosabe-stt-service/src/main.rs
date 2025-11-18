mod audio;
mod config;
mod logging;
mod server;
mod transcription;

#[cfg(windows)]
mod service;

use config::Config;
use transcription::ParakeetTranscriber;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Check if running as Windows service or standalone
    let args: Vec<String> = std::env::args().collect();

    if args.len() > 1 {
        match args[1].as_str() {
            "--service" => {
                // Run as Windows service
                #[cfg(windows)]
                {
                    return service::run()
                        .map_err(|e| anyhow::anyhow!("Service error: {}", e));
                }

                #[cfg(not(windows))]
                {
                    eprintln!("Windows service mode is only available on Windows");
                    std::process::exit(1);
                }
            }
            "--install" => {
                println!("To install as a Windows service, use:");
                println!("  sc create KemosabeSTT binPath=\"<path>\\kemosabe-stt.exe --service\"");
                println!("  sc config KemosabeSTT start=auto");
                println!("  sc start KemosabeSTT");
                return Ok(());
            }
            "--uninstall" => {
                println!("To uninstall the Windows service, use:");
                println!("  sc stop KemosabeSTT");
                println!("  sc delete KemosabeSTT");
                return Ok(());
            }
            "--help" | "-h" => {
                print_help();
                return Ok(());
            }
            _ => {
                eprintln!("Unknown argument: {}", args[1]);
                print_help();
                std::process::exit(1);
            }
        }
    }

    // Run in standalone mode (for development/testing)
    run_standalone().await
}

async fn run_standalone() -> anyhow::Result<()> {
    println!("Kemosabe STT Service v{}", env!("CARGO_PKG_VERSION"));
    println!("Running in standalone mode (not as Windows service)");
    println!();

    // Load configuration
    let config_path = Config::get_config_path();
    println!("Loading config from: {:?}", config_path);

    let config = Config::load(&config_path)?;

    // Initialize logging
    logging::init_logging(&config.logging)?;

    tracing::info!("Kemosabe STT Service starting in standalone mode");

    // Create transcriber
    let transcriber = ParakeetTranscriber::new(config.model.clone());

    // Load model if configured
    if config.model.load_on_startup {
        println!("Loading Parakeet V2 model...");
        println!("Model path: {:?}", config.model.path);
        println!();
        println!("NOTE: This is a placeholder implementation.");
        println!("For production, download the Parakeet V2 model from:");
        println!("  - NVIDIA NGC: https://catalog.ngc.nvidia.com/orgs/nvidia/teams/nemo/models/parakeet-tdt-0.6b");
        println!("  - HuggingFace: https://huggingface.co/nvidia/parakeet-tdt_ctc-0.6b");
        println!();

        match transcriber.load_model() {
            Ok(_) => println!("✓ Model loaded successfully"),
            Err(e) => {
                println!("✗ Failed to load model: {}", e);
                println!();
                println!("The service will continue but transcription will use mock data.");
                println!("To enable real transcription:");
                println!("  1. Download the Parakeet V2 ONNX model");
                println!("  2. Place it in: {:?}", config.model.path);
                println!("  3. Restart the service");
            }
        }
    }

    println!();
    println!("Starting HTTP server...");
    println!("  Address: {}:{}", config.server.host, config.server.port);
    println!("  Endpoints:");
    println!("    GET  /health          - Health check");
    println!("    GET  /status          - Service status");
    println!("    POST /transcribe      - Transcribe audio");
    println!("    POST /start_recording - Start recording");
    println!("    POST /stop_recording  - Stop recording");
    println!();
    println!("Press Ctrl+C to stop");
    println!();

    // Run server
    server::run_server(config, transcriber).await?;

    Ok(())
}

fn print_help() {
    println!("Kemosabe STT Service v{}", env!("CARGO_PKG_VERSION"));
    println!();
    println!("USAGE:");
    println!("  kemosabe-stt [OPTIONS]");
    println!();
    println!("OPTIONS:");
    println!("  --service     Run as Windows service");
    println!("  --install     Show service installation instructions");
    println!("  --uninstall   Show service uninstallation instructions");
    println!("  --help, -h    Show this help message");
    println!();
    println!("EXAMPLES:");
    println!("  # Run in standalone mode (development)");
    println!("  kemosabe-stt");
    println!();
    println!("  # Install as Windows service");
    println!("  sc create KemosabeSTT binPath=\"C:\\Path\\To\\kemosabe-stt.exe --service\"");
    println!("  sc config KemosabeSTT start=auto");
    println!("  sc start KemosabeSTT");
    println!();
    println!("ENDPOINTS:");
    println!("  GET  http://localhost:9876/health");
    println!("  GET  http://localhost:9876/status");
    println!("  POST http://localhost:9876/transcribe");
    println!("  POST http://localhost:9876/start_recording");
    println!("  POST http://localhost:9876/stop_recording");
}
