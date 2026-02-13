<script setup lang="ts">
import { ref, onMounted } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

// State
const serviceRunning = ref(false);
const notificationCount = ref(0);
const scheduledNotifications = ref<any[]>([]);
const logs = ref<string[]>([]);

// Add log function
function addLog(message: string) {
  const timestamp = new Date().toLocaleTimeString();
  logs.value.unshift(`[${timestamp}] ${message}`);
  if (logs.value.length > 10) logs.value.pop();
}

// Initialize on mount
onMounted(async () => {
  addLog('App mounted, initializing...');
  
  // Setup event listener for notifications
  await listen('notification-sent', (event: any) => {
    addLog(`📬 Notification sent: ${event.payload.title}`);
    console.log('Notification sent:', event.payload);
  });
  
  await checkStatus();
  await loadScheduled();
  
  addLog('✅ Notification service initialized');
});

// Check service status
async function checkStatus() {
  try {
    const response: any = await invoke('is_service_running');
    serviceRunning.value = response.data;
    addLog(`Service status: ${response.data ? 'Running ✅' : 'Stopped ❌'}`);
  } catch (error) {
    addLog(`Error checking status: ${error}`);
  }
}

// Load scheduled notifications
async function loadScheduled() {
  try {
    const response: any = await invoke('get_scheduled_notifications');
    scheduledNotifications.value = response.data || [];
    
    const countResponse: any = await invoke('get_notification_count');
    notificationCount.value = countResponse.data || 0;
    
    addLog(`Loaded ${notificationCount.value} scheduled notifications`);
  } catch (error) {
    addLog(`Error loading notifications: ${error}`);
  }
}

// Send immediate notification
async function sendNow() {
  try {
    await invoke('send_immediate_notification', {
      input: {
        title: "Test Notification",
        body: "This notification appears immediately!",
        scheduled_time: null,
        repeat_interval_seconds: null,
        data: { test: true, timestamp: new Date().toISOString() }
      }
    });
    addLog('✅ Immediate notification sent!');
    await loadScheduled();
  } catch (error) {
    addLog(`❌ Error: ${error}`);
  }
}

// Schedule for 10 seconds
async function scheduleIn10Sec() {
  try {
    const time = new Date();
    time.setSeconds(time.getSeconds() + 10);
    
    await invoke('schedule_notification', {
      input: {
        title: "10-Second Reminder",
        body: "This was scheduled 10 seconds ago!",
        scheduled_time: time.toISOString(),
        repeat_interval_seconds: null,
        data: { type: "test", scheduled: true }
      }
    });
    addLog('✅ Notification scheduled for 10 seconds!');
    await loadScheduled();
  } catch (error) {
    addLog(`❌ Error: ${error}`);
  }
}

// Schedule for 30 seconds
async function scheduleIn30Sec() {
  try {
    const time = new Date();
    time.setSeconds(time.getSeconds() + 30);
    
    await invoke('schedule_notification', {
      input: {
        title: "30-Second Reminder",
        body: "This was scheduled 30 seconds ago!",
        scheduled_time: time.toISOString(),
        repeat_interval_seconds: null,
        data: { type: "test", scheduled: true }
      }
    });
    addLog('✅ Notification scheduled for 30 seconds!');
    await loadScheduled();
  } catch (error) {
    addLog(`❌ Error: ${error}`);
  }
}

// Setup repeating notification (every minute for testing)
async function setupRepeating() {
  try {
    const time = new Date();
    time.setSeconds(time.getSeconds() + 60); // Start in 1 minute
    
    await invoke('schedule_repeating_notification', {
      input: {
        title: "Repeating Reminder",
        body: "This repeats every minute! 🔁",
        scheduled_time: time.toISOString(),
        repeat_interval_seconds: 60, // Every minute
        data: { type: "repeating", interval: "1min" }
      }
    });
    addLog('✅ Repeating notification set up (every minute)!');
    await loadScheduled();
  } catch (error) {
    addLog(`❌ Error: ${error}`);
  }
}

// Cancel a notification
async function cancel(id: string) {
  try {
    await invoke('cancel_notification', { notificationId: id });
    addLog(`✅ Cancelled notification: ${id.substring(0, 8)}...`);
    await loadScheduled();
  } catch (error) {
    addLog(`❌ Error: ${error}`);
  }
}

// Clear all notifications
async function clearAll() {
  try {
    await invoke('clear_all_notifications');
    addLog('✅ All notifications cleared!');
    await loadScheduled();
  } catch (error) {
    addLog(`❌ Error: ${error}`);
  }
}

// Format time
function formatTime(isoString: string | null) {
  if (!isoString) return 'Immediate';
  const date = new Date(isoString);
  return date.toLocaleString();
}

// Format interval
function formatInterval(seconds: number | null) {
  if (!seconds) return 'Once';
  if (seconds === 60) return 'Every minute';
  if (seconds === 3600) return 'Every hour';
  if (seconds === 86400) return 'Daily';
  return `Every ${seconds}s`;
}
</script>

<template>
  <main class="container">
    <h1>🔔 Notification Service Tester</h1>
    
    <!-- Status Section -->
    <div class="status-card">
      <h2>Service Status</h2>
      <div class="status-indicator" :class="{ running: serviceRunning }">
        {{ serviceRunning ? '✅ Running' : '❌ Stopped' }}
      </div>
      <p>Scheduled Notifications: <strong>{{ notificationCount }}</strong></p>
      <button @click="checkStatus" class="btn-secondary">Refresh Status</button>
    </div>

    <!-- Quick Actions -->
    <div class="actions-card">
      <h2>Quick Test Actions</h2>
      <div class="button-grid">
        <button @click="sendNow" class="btn-primary">
          📤 Send Now
        </button>
        <button @click="scheduleIn10Sec" class="btn-primary">
          ⏱️ Schedule 10s
        </button>
        <button @click="scheduleIn30Sec" class="btn-primary">
          ⏰ Schedule 30s
        </button>
        <button @click="setupRepeating" class="btn-primary">
          🔁 Repeat Every Min
        </button>
      </div>
      <button @click="clearAll" class="btn-danger" v-if="notificationCount > 0">
        🗑️ Clear All ({{ notificationCount }})
      </button>
    </div>

    <!-- Activity Log -->
    <div class="log-card">
      <h2>Activity Log</h2>
      <div class="log-list">
        <div v-for="(log, index) in logs" :key="index" class="log-item">
          {{ log }}
        </div>
        <div v-if="logs.length === 0" class="log-item empty">
          No activity yet. Try sending a notification!
        </div>
      </div>
    </div>

    <!-- Scheduled Notifications List -->
    <div class="notifications-card" v-if="scheduledNotifications.length > 0">
      <h2>Scheduled Notifications ({{ scheduledNotifications.length }})</h2>
      <div class="notification-list">
        <div v-for="notif in scheduledNotifications" :key="notif.id" class="notification-item">
          <div class="notif-header">
            <strong>{{ notif.title }}</strong>
            <span class="badge">{{ formatInterval(notif.repeat_interval_seconds) }}</span>
          </div>
          <p class="notif-body">{{ notif.body }}</p>
          <div class="notif-footer">
            <small>📅 {{ formatTime(notif.scheduled_time) }}</small>
            <button @click="cancel(notif.id)" class="btn-cancel">Cancel</button>
          </div>
        </div>
      </div>
    </div>

    <!-- Instructions -->
    <div class="info-card">
      <h3>ℹ️ Testing Instructions</h3>
      <ol>
        <li><strong>Send Now</strong> - Sends an immediate notification</li>
        <li><strong>Schedule 10s/30s</strong> - Schedule a notification for 10 or 30 seconds</li>
        <li><strong>Repeat Every Min</strong> - Sets up a notification that repeats every minute</li>
        <li>Watch the <strong>Activity Log</strong> for events</li>
        <li>Notifications will appear in the iOS Notification Center</li>
      </ol>
      <p class="tip">💡 <strong>Tip:</strong> After scheduling, wait and watch for the notification to appear!</p>
    </div>
  </main>
</template>

<style scoped>
.container {
  max-width: 800px;
  margin: 0 auto;
  padding: 20px;
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, Cantarell, sans-serif;
}

h1 {
  text-align: center;
  color: #333;
  margin-bottom: 30px;
  font-size: 2em;
}

h2 {
  color: #555;
  font-size: 1.3em;
  margin-bottom: 15px;
}

h3 {
  color: #666;
  font-size: 1.1em;
  margin-bottom: 10px;
}

/* Cards */
.status-card,
.actions-card,
.log-card,
.notifications-card,
.info-card {
  background: white;
  border-radius: 12px;
  padding: 20px;
  margin-bottom: 20px;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
}

/* Status */
.status-indicator {
  display: inline-block;
  padding: 10px 20px;
  border-radius: 8px;
  font-weight: bold;
  font-size: 1.2em;
  margin: 10px 0;
  background: #f44336;
  color: white;
}

.status-indicator.running {
  background: #4caf50;
}

/* Buttons */
button {
  padding: 12px 24px;
  border: none;
  border-radius: 8px;
  font-size: 1em;
  font-weight: 600;
  cursor: pointer;
  transition: all 0.3s ease;
}

.btn-primary {
  background: #2196f3;
  color: white;
  margin: 5px;
  min-width: 150px;
}

.btn-primary:active {
  background: #1976d2;
  transform: scale(0.98);
}

.btn-secondary {
  background: #607d8b;
  color: white;
  margin-top: 10px;
}

.btn-secondary:active {
  background: #455a64;
}

.btn-danger {
  background: #f44336;
  color: white;
  width: 100%;
  margin-top: 15px;
}

.btn-danger:active {
  background: #d32f2f;
}

.btn-cancel {
  background: #ff5722;
  color: white;
  padding: 6px 12px;
  font-size: 0.9em;
}

.btn-cancel:active {
  background: #e64a19;
}

/* Button Grid */
.button-grid {
  display: grid;
  grid-template-columns: repeat(2, 1fr);
  gap: 10px;
  margin-bottom: 10px;
}

/* Log */
.log-list {
  background: #f5f5f5;
  border-radius: 8px;
  padding: 15px;
  max-height: 200px;
  overflow-y: auto;
}

.log-item {
  padding: 8px;
  margin-bottom: 5px;
  background: white;
  border-radius: 4px;
  font-family: 'Courier New', monospace;
  font-size: 0.9em;
}

.log-item.empty {
  color: #999;
  text-align: center;
}

/* Notifications */
.notification-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.notification-item {
  background: #f8f9fa;
  border-radius: 8px;
  padding: 15px;
  border-left: 4px solid #2196f3;
}

.notif-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 8px;
}

.badge {
  background: #4caf50;
  color: white;
  padding: 4px 8px;
  border-radius: 4px;
  font-size: 0.8em;
}

.notif-body {
  color: #666;
  margin: 8px 0;
}

.notif-footer {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-top: 10px;
}

/* Info Card */
.info-card {
  background: #e3f2fd;
  border-left: 4px solid #2196f3;
}

.info-card ol {
  margin: 10px 0;
  padding-left: 20px;
}

.info-card li {
  margin: 8px 0;
  color: #555;
}

.tip {
  background: #fff3cd;
  padding: 10px;
  border-radius: 6px;
  margin-top: 10px;
  color: #856404;
}

/* Dark mode support */
@media (prefers-color-scheme: dark) {
  .container {
    background: #121212;
    color: #e0e0e0;
  }

  h1, h2, h3 {
    color: #e0e0e0;
  }

  .status-card,
  .actions-card,
  .log-card,
  .notifications-card {
    background: #1e1e1e;
  }

  .log-list {
    background: #2a2a2a;
  }

  .log-item {
    background: #333;
    color: #e0e0e0;
  }

  .notification-item {
    background: #2a2a2a;
    color: #e0e0e0;
  }

  .notif-body {
    color: #b0b0b0;
  }

  .info-card {
    background: #1a2332;
  }

  .tip {
    background: #3a3020;
    color: #ffd54f;
  }
}

/* Mobile responsive */
@media (max-width: 600px) {
  .button-grid {
    grid-template-columns: 1fr;
  }

  h1 {
    font-size: 1.5em;
  }
}
</style>
