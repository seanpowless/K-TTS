# Development Guide

This guide covers development, testing, and contribution workflows for Kemosabe STT.

## Prerequisites

- **Rust**: 1.70+ (install from https://rustup.rs/)
- **Windows**: 10/11 64-bit
- **Visual Studio Build Tools**: For Windows-specific dependencies
- **NSIS** (optional): For building installer

## Setup Development Environment

### 1. Clone Repository

```bash
git clone https://github.com/your-org/kemosabe-stt.git
cd kemosabe-stt
```

### 2. Install Dependencies

```bash
# Update Rust
rustup update

# Install required targets
rustup target add x86_64-pc-windows-msvc
```

### 3. Build Project

```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release
```

### 4. Run in Development Mode

```bash
# Run service in standalone mode (not as Windows service)
cargo run --release -p kemosabe-stt-service

# In another terminal, test with CLI
cargo run --release -p kemosabe-stt-cli -- status
```

## Project Architecture

### Service Components

```
kemosabe-stt-service/
├── main.rs          # Entry point, arg parsing
├── service.rs       # Windows service wrapper
├── server.rs        # HTTP API (Axum)
├── transcription.rs # Parakeet V2 integration
├── audio.rs         # Audio capture, VAD
├── config.rs        # Configuration management
└── logging.rs       # Logging setup
```

### Key Dependencies

- **axum**: HTTP server framework
- **tokio**: Async runtime
- **cpal**: Cross-platform audio I/O
- **windows-service**: Windows service APIs
- **serde**: Serialization/deserialization

## Testing

### Unit Tests

```bash
# Run all tests
cargo test

# Run specific package tests
cargo test -p kemosabe-stt-service

# Run with output
cargo test -- --nocapture
```

### Integration Tests

```bash
# Start service in standalone mode
cargo run --release -p kemosabe-stt-service &

# Wait for startup
sleep 5

# Run CLI tests
cargo run --release -p kemosabe-stt-cli -- test
cargo run --release -p kemosabe-stt-cli -- status

# Test API endpoints
curl http://localhost:9876/health
curl http://localhost:9876/status
```

### Manual Testing

```bash
# Test recording
kemosabe-cli record

# Test file transcription
kemosabe-cli transcribe test.wav

# Test browser extension
# 1. Load extension in Chrome
# 2. Click icon
# 3. Start recording
# 4. Verify transcription
```

## Code Style

### Formatting

```bash
# Format all code
cargo fmt

# Check formatting
cargo fmt -- --check
```

### Linting

```bash
# Run clippy
cargo clippy

# Fix clippy warnings
cargo clippy --fix
```

### Documentation

```bash
# Generate documentation
cargo doc --no-deps --open

# Check for documentation issues
cargo doc --no-deps 2>&1 | grep warning
```

## Debugging

### Service Debugging

```bash
# Run with verbose logging
$env:RUST_LOG="debug"
cargo run --release -p kemosabe-stt-service

# Run with trace logging
$env:RUST_LOG="trace"
cargo run --release -p kemosabe-stt-service
```

### Attach Debugger

1. Use Visual Studio Code with rust-analyzer
2. Set breakpoints in source
3. Run in debug mode (F5)

### View Logs

```powershell
# Tail logs
Get-Content "C:\ProgramData\KemosabeSTT\logs\kemosabe-stt.log" -Tail 50 -Wait

# Search logs
Select-String -Path "C:\ProgramData\KemosabeSTT\logs\*.log" -Pattern "ERROR"
```

## Adding Features

### 1. HTTP Endpoint

Edit `src/server.rs`:

```rust
async fn my_new_endpoint(
    State(state): State<AppState>,
    Json(request): Json<MyRequest>,
) -> Result<Json<MyResponse>, AppError> {
    // Implementation
    Ok(Json(MyResponse { /* ... */ }))
}

// Add to router in create_router()
Router::new()
    .route("/my-endpoint", post(my_new_endpoint))
    // ...
```

### 2. Configuration Option

Edit `src/config.rs`:

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MyConfig {
    pub my_option: String,
}

// Add to main Config struct
pub struct Config {
    // ...
    pub my_config: MyConfig,
}
```

### 3. CLI Command

Edit `kemosabe-stt-cli/src/main.rs`:

```rust
#[derive(Subcommand)]
enum Commands {
    // ...
    MyCommand {
        arg: String,
    },
}

// Add handler
match cli.command {
    Commands::MyCommand { arg } => {
        handle_my_command(&arg).await?;
    }
    // ...
}
```

## Building Releases

### Build Binaries

```bash
# Release build with optimizations
cargo build --release

# Output in target/release/:
# - kemosabe-stt.exe
# - kemosabe-cli.exe
```

### Create Installer

```bash
# NSIS installer
makensis installer/setup.nsi

# Output: installer/KemosabeSTT-Setup-1.0.0.exe
```

### Version Bump

1. Update version in `Cargo.toml` files
2. Update version in `installer/setup.nsi`
3. Update `CHANGELOG.md`
4. Commit and tag:
   ```bash
   git commit -am "Bump version to 1.1.0"
   git tag v1.1.0
   git push origin main --tags
   ```

## Performance Optimization

### Profiling

```bash
# Install cargo-flamegraph
cargo install flamegraph

# Profile the service
cargo flamegraph -p kemosabe-stt-service
```

### Benchmarking

Create benchmarks in `benches/`:

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn benchmark_transcription(c: &mut Criterion) {
    c.bench_function("transcribe_1s", |b| {
        b.iter(|| {
            // Benchmark code
        });
    });
}

criterion_group!(benches, benchmark_transcription);
criterion_main!(benches);
```

Run benchmarks:

```bash
cargo bench
```

## Continuous Integration

### GitHub Actions Example

```yaml
name: CI

on: [push, pull_request]

jobs:
  test:
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v3
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
      - name: Build
        run: cargo build --release
      - name: Test
        run: cargo test --all
      - name: Clippy
        run: cargo clippy -- -D warnings
```

## Troubleshooting

### Build Errors

```bash
# Clean build
cargo clean

# Update dependencies
cargo update

# Check for conflicts
cargo tree
```

### Runtime Issues

```bash
# Enable all logging
$env:RUST_LOG="kemosabe_stt_service=trace"

# Check for port conflicts
netstat -ano | findstr :9876

# Verify permissions
icacls "C:\ProgramData\KemosabeSTT"
```

## Contributing

1. Fork the repository
2. Create feature branch: `git checkout -b feature/my-feature`
3. Make changes and add tests
4. Run tests: `cargo test`
5. Format code: `cargo fmt`
6. Check lints: `cargo clippy`
7. Commit: `git commit -am "Add feature"`
8. Push: `git push origin feature/my-feature`
9. Create Pull Request

## Code Review Checklist

- [ ] Code follows Rust style guidelines
- [ ] All tests pass
- [ ] New features have tests
- [ ] Documentation updated
- [ ] No clippy warnings
- [ ] Performance impact considered
- [ ] Error handling is robust
- [ ] Logging is appropriate

## Resources

- **Rust Book**: https://doc.rust-lang.org/book/
- **Axum Docs**: https://docs.rs/axum/
- **Tokio Docs**: https://tokio.rs/
- **Windows Services**: https://docs.microsoft.com/en-us/windows/win32/services/

## Support

- Open issues on GitHub
- Check existing documentation
- Review logs for errors
- Ask in discussions

---

Happy coding! 🦀
