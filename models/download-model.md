# Downloading Parakeet V2 Model

The Kemosabe STT service requires the Parakeet V2 model for transcription. This guide explains how to download and set it up.

## Model Information

- **Name**: Parakeet TDT 0.6B v2
- **Size**: ~473 MB (INT8 quantized)
- **Language**: English only
- **Provider**: NVIDIA NeMo
- **License**: Check NVIDIA's licensing terms

## Download Options

### Option 1: NVIDIA NGC (Recommended)

1. Visit: https://catalog.ngc.nvidia.com/orgs/nvidia/teams/nemo/models/parakeet-tdt-0.6b

2. Download the model files

3. Extract to: `C:\ProgramData\KemosabeSTT\models\parakeet-tdt-0.6b-v2-int8\`

### Option 2: HuggingFace

1. Visit: https://huggingface.co/nvidia/parakeet-tdt_ctc-0.6b

2. Download model files using git-lfs or the web interface:
   ```bash
   git lfs install
   git clone https://huggingface.co/nvidia/parakeet-tdt_ctc-0.6b
   ```

3. Move to: `C:\ProgramData\KemosabeSTT\models\parakeet-tdt-0.6b-v2-int8\`

### Option 3: Direct Download Script (PowerShell)

```powershell
# Create model directory
$modelDir = "C:\ProgramData\KemosabeSTT\models\parakeet-tdt-0.6b-v2-int8"
New-Item -ItemType Directory -Path $modelDir -Force

# Download from HuggingFace
$baseUrl = "https://huggingface.co/nvidia/parakeet-tdt_ctc-0.6b/resolve/main"

# List of required files (adjust based on actual model structure)
$files = @(
    "model.onnx",
    "config.json",
    "tokenizer.json",
    "vocab.txt"
)

foreach ($file in $files) {
    $url = "$baseUrl/$file"
    $output = Join-Path $modelDir $file

    Write-Host "Downloading $file..."
    Invoke-WebRequest -Uri $url -OutFile $output
}

Write-Host "Model downloaded successfully!"
```

## Model Structure

After download, your model directory should look like:

```
C:\ProgramData\KemosabeSTT\models\parakeet-tdt-0.6b-v2-int8\
├── model.onnx         # Main model file
├── config.json        # Model configuration
├── tokenizer.json     # Tokenizer configuration
└── vocab.txt          # Vocabulary file
```

## Integration Notes

### Current Implementation

The current codebase uses a **placeholder implementation** for the transcription engine. The actual Parakeet V2 integration requires:

1. **ONNX Runtime** integration via the `ort` crate
2. **Preprocessing**: Mel spectrogram computation
3. **Post-processing**: Token decoding and text formatting

### Production Integration Steps

To integrate the real model:

1. **Add ONNX Runtime dependency** to `Cargo.toml`:
   ```toml
   ort = { version = "2.0", features = ["cuda"] }  # or cpu-only features
   ```

2. **Update `transcription.rs`**:
   - Load ONNX model in `load_model()`
   - Implement mel spectrogram in `preprocessing`
   - Run inference in `transcribe()`
   - Decode tokens to text

3. **Example code** (simplified):
   ```rust
   use ort::{Session, SessionBuilder};

   pub struct ParakeetTranscriber {
       session: Option<Session>,
       // ...
   }

   impl ParakeetTranscriber {
       pub fn load_model(&mut self) -> Result<()> {
           let model_path = self.config.path.join("model.onnx");
           self.session = Some(
               SessionBuilder::new()?
                   .with_optimization_level(GraphOptimizationLevel::Level3)?
                   .with_intra_threads(num_cpus::get() as i16)?
                   .commit_from_file(&model_path)?
           );
           Ok(())
       }

       pub fn transcribe(&self, audio: &[f32]) -> Result<String> {
           // 1. Compute mel spectrogram
           let mel_spec = compute_mel_spectrogram(audio)?;

           // 2. Run inference
           let outputs = self.session.run(inputs)?;

           // 3. Decode tokens
           let text = decode_tokens(outputs)?;

           Ok(text)
       }
   }
   ```

## Verification

To verify the model is set up correctly:

```powershell
# Check if files exist
Test-Path "C:\ProgramData\KemosabeSTT\models\parakeet-tdt-0.6b-v2-int8\model.onnx"

# Check service status
kemosabe-cli status
```

The status should show:
```
Model Loaded:    Yes
Model Name:      parakeet-v2-int8
```

## Model Conversion (Advanced)

If the model is not in ONNX format:

1. **PyTorch to ONNX**:
   ```python
   import torch
   from nemo.collections.asr.models import ASRModel

   # Load NeMo model
   model = ASRModel.from_pretrained("nvidia/parakeet-tdt_ctc-0.6b")

   # Export to ONNX
   model.export("model.onnx", onnx_opset_version=14)
   ```

2. **Quantize to INT8** (for CPU performance):
   ```python
   from onnxruntime.quantization import quantize_dynamic

   quantize_dynamic(
       "model.onnx",
       "model-int8.onnx",
       weight_type=QuantType.QInt8
   )
   ```

## Troubleshooting

### "Model path does not exist" error

- Verify the path in `config.json` matches the actual model location
- Check file permissions (service needs read access)

### "Failed to load model" error

- Ensure all required files are present
- Check ONNX Runtime is installed
- Verify model format is compatible

### Performance Issues

- Use INT8 quantized model for CPU
- Ensure sufficient RAM (at least 2GB free)
- Close other CPU-intensive applications

## Alternative Models

While Parakeet V2 is recommended, you could also use:

- **Whisper** (OpenAI) - More accurate but slower
- **Wav2Vec 2.0** (Facebook) - Good for research
- **QuartzNet** (NVIDIA) - Smaller, faster

See the integration guide for adapting the code to different models.

## License and Terms

- Review NVIDIA's license terms before using Parakeet V2
- Ensure compliance with model usage restrictions
- Respect rate limits when downloading

## Resources

- **NVIDIA NeMo**: https://github.com/NVIDIA/NeMo
- **ONNX Runtime**: https://onnxruntime.ai/
- **Model Card**: https://huggingface.co/nvidia/parakeet-tdt_ctc-0.6b
- **Documentation**: https://docs.nvidia.com/nemo-framework/
