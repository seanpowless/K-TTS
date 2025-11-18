// Background service worker for Kemosabe STT extension
// Currently minimal - can be extended for persistent connections, notifications, etc.

const SERVICE_URL = 'http://localhost:9876';

// Listen for extension icon clicks
chrome.action.onClicked.addListener((tab) => {
  // Open popup (default behavior)
  console.log('Extension icon clicked');
});

// Optional: Check service health periodically
async function checkServiceHealth() {
  try {
    const response = await fetch(`${SERVICE_URL}/health`);
    const data = await response.json();

    if (data.healthy) {
      console.log('Kemosabe STT service is healthy');
      // Could update badge or icon here
      chrome.action.setBadgeText({ text: '' });
    } else {
      console.warn('Kemosabe STT service is unhealthy');
      chrome.action.setBadgeText({ text: '!' });
      chrome.action.setBadgeBackgroundColor({ color: '#ef4444' });
    }
  } catch (error) {
    console.error('Service health check failed:', error);
    chrome.action.setBadgeText({ text: '✕' });
    chrome.action.setBadgeBackgroundColor({ color: '#dc2626' });
  }
}

// Check health on startup and every 5 minutes
checkServiceHealth();
setInterval(checkServiceHealth, 5 * 60 * 1000);

// Handle messages from popup or content scripts
chrome.runtime.onMessage.addListener((message, sender, sendResponse) => {
  if (message.type === 'CHECK_SERVICE') {
    checkServiceHealth().then(() => {
      sendResponse({ success: true });
    });
    return true; // Keep channel open for async response
  }
});
