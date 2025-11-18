use crate::audio::{AudioCapture, AudioChunk, SimpleVAD, VADResult};
use crate::config::{Config, ServerConfig};
use crate::transcription::{ParakeetTranscriber, TranscriptionResult};
use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Json},
    routing::{get, post},
    Router,
};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState {
    config: Config,
    transcriber: Arc<ParakeetTranscriber>,
    audio_capture: Arc<AudioCapture>,
    recording_sessions: Arc<Mutex<HashMap<String, RecordingSession>>>,
    start_time: Instant,
}

struct RecordingSession {
    id: String,
    audio_buffer: Vec<f32>,
    vad: SimpleVAD,
    rx: mpsc::UnboundedReceiver<AudioChunk>,
    tx: mpsc::UnboundedSender<AudioChunk>,
}

impl AppState {
    pub fn new(config: Config, transcriber: ParakeetTranscriber) -> Self {
        let audio_capture = AudioCapture::new(config.audio.clone());

        Self {
            audio_capture: Arc::new(audio_capture),
            transcriber: Arc::new(transcriber),
            recording_sessions: Arc::new(Mutex::new(HashMap::new())),
            config,
            start_time: Instant::now(),
        }
    }
}

pub async fn run_server(config: Config, transcriber: ParakeetTranscriber) -> anyhow::Result<()> {
    let state = AppState::new(config.clone(), transcriber);

    let app = create_router(state);

    let addr = SocketAddr::from((
        config.server.host.parse::<std::net::IpAddr>()?,
        config.server.port,
    ));

    tracing::info!("Starting HTTP server on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health_check))
        .route("/status", get(get_status))
        .route("/transcribe", post(transcribe_audio))
        .route("/start_recording", post(start_recording))
        .route("/stop_recording", post(stop_recording))
        .with_state(state)
}

// ========== API Handlers ==========

async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse { healthy: true })
}

async fn get_status(State(state): State<AppState>) -> Json<StatusResponse> {
    let audio_device = AudioCapture::get_default_device().unwrap_or_else(|_| "unknown".to_string());

    Json(StatusResponse {
        status: if state.transcriber.is_loaded() {
            "ready".to_string()
        } else {
            "starting".to_string()
        },
        model_loaded: state.transcriber.is_loaded(),
        model_name: state.config.model.name.clone(),
        audio_device,
        version: env!("CARGO_PKG_VERSION").to_string(),
        uptime_seconds: state.start_time.elapsed().as_secs(),
    })
}

async fn transcribe_audio(
    State(state): State<AppState>,
    Json(request): Json<TranscribeRequest>,
) -> Result<Json<TranscribeResponse>, AppError> {
    match request.command.as_str() {
        "transcribe_audio" => {
            let audio_data = request
                .audio
                .ok_or_else(|| AppError::BadRequest("Missing audio data".to_string()))?;

            // Decode base64 audio
            let audio_bytes = base64::decode(&audio_data)
                .map_err(|e| AppError::BadRequest(format!("Invalid base64: {}", e)))?;

            // Parse audio based on format
            let samples = match request.format.as_deref().unwrap_or("wav") {
                "wav" => parse_wav_audio(&audio_bytes)?,
                _ => {
                    return Err(AppError::BadRequest(
                        "Unsupported audio format".to_string(),
                    ))
                }
            };

            // Transcribe
            let result = state
                .transcriber
                .transcribe(&samples)
                .map_err(|e| AppError::Internal(e.to_string()))?;

            Ok(Json(TranscribeResponse::Success {
                status: "success".to_string(),
                text: result.text,
                processing_time_ms: result.processing_time_ms,
                model: result.model_name,
            }))
        }
        _ => Err(AppError::BadRequest(format!(
            "Unknown command: {}",
            request.command
        ))),
    }
}

async fn start_recording(State(state): State<AppState>) -> Result<Json<RecordingResponse>, AppError> {
    let session_id = Uuid::new_v4().to_string();
    let (tx, rx) = mpsc::unbounded_channel();

    let vad = SimpleVAD::new(
        state.config.audio.vad_threshold,
        state.config.audio.silence_duration_ms,
        state.config.audio.sample_rate,
    );

    let session = RecordingSession {
        id: session_id.clone(),
        audio_buffer: Vec::new(),
        vad,
        rx,
        tx: tx.clone(),
    };

    // Start audio capture
    state
        .audio_capture
        .start_recording(tx)
        .map_err(|e| AppError::Internal(e.to_string()))?;

    state
        .recording_sessions
        .lock()
        .insert(session_id.clone(), session);

    tracing::info!("Started recording session: {}", session_id);

    Ok(Json(RecordingResponse::Recording {
        status: "recording".to_string(),
        session_id,
    }))
}

async fn stop_recording(
    State(state): State<AppState>,
    Json(request): Json<StopRecordingRequest>,
) -> Result<Json<TranscribeResponse>, AppError> {
    let mut sessions = state.recording_sessions.lock();

    let mut session = sessions
        .remove(&request.session_id)
        .ok_or_else(|| AppError::NotFound("Session not found".to_string()))?;

    // Stop audio capture
    state
        .audio_capture
        .stop_recording()
        .map_err(|e| AppError::Internal(e.to_string()))?;

    tracing::info!("Stopped recording session: {}", request.session_id);

    // Process remaining audio chunks with VAD
    let mut final_audio = Vec::new();
    let mut speech_detected = false;

    while let Ok(chunk) = session.rx.try_recv() {
        match session.vad.process_chunk(&chunk) {
            VADResult::Speech => {
                speech_detected = true;
                final_audio.extend_from_slice(&chunk.samples);
            }
            VADResult::Silence if speech_detected => {
                // Include silence during speech
                final_audio.extend_from_slice(&chunk.samples);
            }
            VADResult::EndOfSpeech => {
                // Speech ended, stop processing
                break;
            }
            _ => {}
        }
    }

    // Add session buffer
    final_audio.append(&mut session.audio_buffer);

    if final_audio.is_empty() {
        return Ok(Json(TranscribeResponse::Success {
            status: "success".to_string(),
            text: String::new(),
            processing_time_ms: 0,
            model: state.config.model.name.clone(),
        }));
    }

    // Transcribe
    let result = state
        .transcriber
        .transcribe(&final_audio)
        .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(TranscribeResponse::Success {
        status: "success".to_string(),
        text: result.text,
        processing_time_ms: result.processing_time_ms,
        model: result.model_name,
    }))
}

// ========== Request/Response Types ==========

#[derive(Debug, Deserialize)]
pub struct TranscribeRequest {
    pub command: String,
    #[serde(default)]
    pub audio: Option<String>,
    #[serde(default)]
    pub format: Option<String>,
    #[serde(default)]
    pub sample_rate: Option<u32>,
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum TranscribeResponse {
    Success {
        status: String,
        text: String,
        processing_time_ms: u64,
        model: String,
    },
    Error {
        status: String,
        error: String,
        code: String,
    },
}

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub healthy: bool,
}

#[derive(Debug, Serialize)]
pub struct StatusResponse {
    pub status: String,
    pub model_loaded: bool,
    pub model_name: String,
    pub audio_device: String,
    pub version: String,
    pub uptime_seconds: u64,
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum RecordingResponse {
    Recording { status: String, session_id: String },
}

#[derive(Debug, Deserialize)]
pub struct StopRecordingRequest {
    pub session_id: String,
}

// ========== Error Handling ==========

#[derive(Debug)]
pub enum AppError {
    BadRequest(String),
    NotFound(String),
    Internal(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, error_message, code) = match self {
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg, "BAD_REQUEST"),
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg, "NOT_FOUND"),
            AppError::Internal(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg, "INTERNAL_ERROR"),
        };

        let body = Json(TranscribeResponse::Error {
            status: "error".to_string(),
            error: error_message,
            code: code.to_string(),
        });

        (status, body).into_response()
    }
}

// ========== Utilities ==========

fn parse_wav_audio(bytes: &[u8]) -> Result<Vec<f32>, AppError> {
    let cursor = std::io::Cursor::new(bytes);
    let reader = hound::WavReader::new(cursor)
        .map_err(|e| AppError::BadRequest(format!("Invalid WAV file: {}", e)))?;

    let spec = reader.spec();

    let samples: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => reader
            .into_samples::<f32>()
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::BadRequest(format!("Error reading samples: {}", e)))?,
        hound::SampleFormat::Int => {
            let max_val = 2_i32.pow(spec.bits_per_sample as u32 - 1) as f32;
            reader
                .into_samples::<i32>()
                .map(|s| s.map(|v| v as f32 / max_val))
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| AppError::BadRequest(format!("Error reading samples: {}", e)))?
        }
    };

    // Convert to mono if needed
    let mono_samples = if spec.channels > 1 {
        crate::audio::convert_to_mono(&samples, spec.channels as usize)
    } else {
        samples
    };

    // Resample to 16kHz if needed
    let resampled = if spec.sample_rate != 16000 {
        crate::audio::resample_audio(&mono_samples, spec.sample_rate, 16000)
            .map_err(|e| AppError::Internal(format!("Resampling failed: {}", e)))?
    } else {
        mono_samples
    };

    Ok(resampled)
}
