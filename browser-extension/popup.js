const SERVICE_URL = 'http://localhost:9876';
let recording = false;
let sessionId = null;
let lastTranscription = '';

// DOM elements
const recordBtn = document.getElementById('record');
const pasteBtn = document.getElementById('paste');
const copyBtn = document.getElementById('copy');
const statusEl = document.getElementById('status');
const resultEl = document.getElementById('result');
const metadataEl = document.getElementById('metadata');

// Event listeners
recordBtn.addEventListener('click', toggleRecording);
pasteBtn.addEventListener('click', pasteLast);
copyBtn.addEventListener('click', copyLast);

async function toggleRecording() {
  if (!recording) {
    await startRecording();
  } else {
    await stopRecording();
  }
}

async function startRecording() {
  try {
    setStatus('Starting recording...', 'recording');
    recordBtn.disabled = true;

    const response = await fetch(`${SERVICE_URL}/start_recording`, {
      method: 'POST'
    });

    if (!response.ok) {
      throw new Error(`HTTP ${response.status}`);
    }

    const data = await response.json();

    if (data.status === 'recording') {
      recording = true;
      sessionId = data.session_id;
      recordBtn.textContent = 'Stop Recording';
      recordBtn.classList.add('recording');
      setStatus('Recording... Click to stop', 'recording');
    }
  } catch (error) {
    console.error('Failed to start recording:', error);
    setStatus('Service not available', 'error');
  } finally {
    recordBtn.disabled = false;
  }
}

async function stopRecording() {
  try {
    setStatus('Processing...', 'recording');
    recordBtn.disabled = true;

    const response = await fetch(`${SERVICE_URL}/stop_recording`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ session_id: sessionId })
    });

    if (!response.ok) {
      throw new Error(`HTTP ${response.status}`);
    }

    const data = await response.json();

    recording = false;
    sessionId = null;
    recordBtn.textContent = 'Start Recording';
    recordBtn.classList.remove('recording');

    if (data.status === 'success') {
      lastTranscription = data.text;
      resultEl.textContent = data.text;
      metadataEl.textContent = `${data.processing_time_ms}ms • ${data.model}`;
      setStatus('Ready', 'ready');
    } else {
      throw new Error(data.error || 'Unknown error');
    }
  } catch (error) {
    console.error('Failed to stop recording:', error);
    setStatus('Error: ' + error.message, 'error');
    recording = false;
    sessionId = null;
    recordBtn.textContent = 'Start Recording';
    recordBtn.classList.remove('recording');
  } finally {
    recordBtn.disabled = false;
  }
}

async function pasteLast() {
  if (!lastTranscription) {
    setStatus('No transcription to paste', 'error');
    return;
  }

  try {
    const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });

    await chrome.scripting.executeScript({
      target: { tabId: tab.id },
      func: (text) => {
        const el = document.activeElement;
        if (el && (el.tagName === 'TEXTAREA' || el.tagName === 'INPUT' || el.isContentEditable)) {
          if (el.isContentEditable) {
            document.execCommand('insertText', false, text);
          } else {
            const start = el.selectionStart;
            const end = el.selectionEnd;
            const value = el.value;
            el.value = value.substring(0, start) + text + value.substring(end);
            el.selectionStart = el.selectionEnd = start + text.length;
          }
        } else {
          // Fallback to clipboard
          navigator.clipboard.writeText(text);
        }
      },
      args: [lastTranscription]
    });

    setStatus('Pasted!', 'ready');
    setTimeout(() => setStatus('Ready', 'ready'), 2000);
  } catch (error) {
    console.error('Failed to paste:', error);
    setStatus('Paste failed - copied to clipboard', 'error');
    navigator.clipboard.writeText(lastTranscription);
  }
}

async function copyLast() {
  if (!lastTranscription) {
    setStatus('No transcription to copy', 'error');
    return;
  }

  try {
    await navigator.clipboard.writeText(lastTranscription);
    setStatus('Copied to clipboard!', 'ready');
    setTimeout(() => setStatus('Ready', 'ready'), 2000);
  } catch (error) {
    console.error('Failed to copy:', error);
    setStatus('Copy failed', 'error');
  }
}

function setStatus(message, type) {
  statusEl.textContent = message;
  statusEl.className = `status ${type}`;
}

// Check service status on load
async function checkServiceStatus() {
  try {
    const response = await fetch(`${SERVICE_URL}/status`);

    if (!response.ok) {
      throw new Error('Service not responding');
    }

    const data = await response.json();

    if (data.status === 'ready') {
      setStatus('Ready', 'ready');
    } else {
      setStatus('Service starting...', 'recording');
    }
  } catch (error) {
    console.error('Service check failed:', error);
    setStatus('Service offline', 'error');
    recordBtn.disabled = true;
    pasteBtn.disabled = true;
  }
}

// Initialize
checkServiceStatus();
