# Kemosabe STT Browser Extension

Chrome/Edge browser extension for speech-to-text using the Kemosabe STT service.

## Features

- 🎤 One-click recording with visual feedback
- 📝 Automatic transcription via local service
- 📋 Paste directly into input fields or copy to clipboard
- 🎨 Clean, modern dark UI
- ⚡ Fast and responsive

## Installation

### Prerequisites

1. Kemosabe STT service must be running on `localhost:9876`
2. Chrome, Edge, or other Chromium-based browser

### Load Extension

1. Open browser and navigate to:
   - **Chrome**: `chrome://extensions/`
   - **Edge**: `edge://extensions/`

2. Enable "Developer mode" (toggle in top right)

3. Click "Load unpacked"

4. Select the `browser-extension` directory

5. Extension icon should appear in toolbar

## Usage

1. Click the extension icon in browser toolbar
2. Click "Start Recording" to begin
3. Speak clearly into your microphone
4. Click "Stop Recording" when done
5. Transcription appears in the result box
6. Click "Paste" to insert into active input field
7. Or click "Copy" to copy to clipboard

## Status Indicators

- **Green "Ready"**: Service is running and ready
- **Yellow "Recording"**: Currently recording audio
- **Red "Service offline"**: Cannot connect to service

## Troubleshooting

### "Service offline" error

- Ensure Kemosabe STT service is running
- Check service is listening on `localhost:9876`
- Run `kemosabe-cli test` to verify service

### Recording doesn't start

- Grant microphone permission to browser
- Check default microphone in system settings
- Verify audio device in service status

### Paste doesn't work

- Click into a text field before pasting
- Grant "activeTab" permission if prompted
- Use "Copy" button as fallback

## Development

### File Structure

```
browser-extension/
├── manifest.json      # Extension metadata
├── popup.html         # Popup UI
├── popup.js          # Popup logic
├── background.js     # Service worker
├── icons/            # Extension icons
└── README.md         # This file
```

### Testing Changes

1. Make changes to extension files
2. Go to extensions page
3. Click reload icon on Kemosabe STT extension
4. Test changes

## Privacy

- All processing happens locally
- No data sent to external servers
- Microphone access only when recording
- Transcriptions not stored by extension

## License

Same as Kemosabe STT service.
