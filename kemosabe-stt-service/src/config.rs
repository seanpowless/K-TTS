use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub model: ModelConfig,
    pub audio: AudioConfig,
    pub logging: LoggingConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    #[serde(default = "default_host")]
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default)]
    pub enable_cors: bool,
    #[serde(default = "default_max_concurrent")]
    pub max_concurrent_requests: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelConfig {
    #[serde(default = "default_model_name")]
    pub name: String,
    pub path: PathBuf,
    #[serde(default = "default_true")]
    pub load_on_startup: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioConfig {
    #[serde(default = "default_sample_rate")]
    pub sample_rate: u32,
    #[serde(default = "default_channels")]
    pub channels: u16,
    #[serde(default = "default_device")]
    pub device: String,
    #[serde(default = "default_vad_threshold")]
    pub vad_threshold: f32,
    #[serde(default = "default_silence_duration")]
    pub silence_duration_ms: u64,
    #[serde(default = "default_pre_speech_buffer")]
    pub pre_speech_buffer_ms: u64,
    #[serde(default = "default_post_speech_buffer")]
    pub post_speech_buffer_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    #[serde(default = "default_log_level")]
    pub level: String,
    #[serde(default = "default_true")]
    pub log_to_file: bool,
    pub log_file: Option<PathBuf>,
    #[serde(default)]
    pub log_to_event_log: bool,
}

// Default value functions
fn default_host() -> String {
    "127.0.0.1".to_string()
}

fn default_port() -> u16 {
    9876
}

fn default_max_concurrent() -> usize {
    4
}

fn default_model_name() -> String {
    "parakeet-v2-int8".to_string()
}

fn default_true() -> bool {
    true
}

fn default_sample_rate() -> u32 {
    16000
}

fn default_channels() -> u16 {
    1
}

fn default_device() -> String {
    "default".to_string()
}

fn default_vad_threshold() -> f32 {
    0.5
}

fn default_silence_duration() -> u64 {
    1500
}

fn default_pre_speech_buffer() -> u64 {
    300
}

fn default_post_speech_buffer() -> u64 {
    300
}

fn default_log_level() -> String {
    "info".to_string()
}

impl Default for Config {
    fn default() -> Self {
        Self {
            server: ServerConfig::default(),
            model: ModelConfig::default(),
            audio: AudioConfig::default(),
            logging: LoggingConfig::default(),
        }
    }
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: default_host(),
            port: default_port(),
            enable_cors: false,
            max_concurrent_requests: default_max_concurrent(),
        }
    }
}

impl Default for ModelConfig {
    fn default() -> Self {
        Self {
            name: default_model_name(),
            path: PathBuf::from(r"C:\ProgramData\KemosabeSTT\models\parakeet-tdt-0.6b-v2-int8"),
            load_on_startup: true,
        }
    }
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            sample_rate: default_sample_rate(),
            channels: default_channels(),
            device: default_device(),
            vad_threshold: default_vad_threshold(),
            silence_duration_ms: default_silence_duration(),
            pre_speech_buffer_ms: default_pre_speech_buffer(),
            post_speech_buffer_ms: default_post_speech_buffer(),
        }
    }
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: default_log_level(),
            log_to_file: true,
            log_file: Some(PathBuf::from(r"C:\ProgramData\KemosabeSTT\logs\kemosabe-stt.log")),
            log_to_event_log: false,
        }
    }
}

impl Config {
    pub fn load(path: &PathBuf) -> anyhow::Result<Self> {
        if path.exists() {
            let content = std::fs::read_to_string(path)?;
            let config: Config = serde_json::from_str(&content)?;
            Ok(config)
        } else {
            // Create default config
            let config = Config::default();
            config.save(path)?;
            Ok(config)
        }
    }

    pub fn save(&self, path: &PathBuf) -> anyhow::Result<()> {
        // Ensure parent directory exists
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(path, content)?;
        Ok(())
    }

    pub fn get_config_path() -> PathBuf {
        PathBuf::from(r"C:\ProgramData\KemosabeSTT\config.json")
    }
}
