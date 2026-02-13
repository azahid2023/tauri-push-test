# Mobile Notification Guide (iOS & Android)

## Overview

The background notification service works on iOS and Android by emitting events that your frontend can listen to and display using Tauri's notification plugin.

## ✅ iOS Build Fixed

The iOS compilation error has been resolved by making `notify-rust` desktop-only. The service now works seamlessly on mobile platforms.

## How It Works on Mobile

### Architecture

```
┌──────────────────────────────────────┐
│     Rust Background Service          │
│  • Schedules notifications           │
│  • Checks queue every second         │
│  • Emits "notification-sent" events  │
└─────────────┬────────────────────────┘
              │ Event
              ▼
┌──────────────────────────────────────┐
│     Frontend Event Listener          │
│  • Listens to "notification-sent"   │
│  • Receives notification payload     │
└─────────────┬────────────────────────┘
              │
              ▼
┌──────────────────────────────────────┐
│  Tauri Notification Plugin           │
│  • Shows native iOS/Android notif    │
└──────────────────────────────────────┘
```

## Frontend Implementation for iOS/Android

### 1. Install Tauri API

If not already installed:
```bash
npm install @tauri-apps/api
```

### 2. Listen for Notification Events

Create a notification handler in your Vue/React app:

```typescript
// notification-handler.ts
import { listen } from '@tauri-apps/api/event';
import { sendNotification, isPermissionGranted, requestPermission } from '@tauri-apps/plugin-notification';

interface NotificationPayload {
  id: string;
  title: string;
  body: string;
  scheduled_time: string | null;
  repeat_interval_seconds: number | null;
  data: Record<string, any> | null;
  created_at: string;
}

export async function initMobileNotifications() {
  // Request notification permission on mobile
  let permissionGranted = await isPermissionGranted();
  
  if (!permissionGranted) {
    const permission = await requestPermission();
    permissionGranted = permission === 'granted';
  }
  
  if (!permissionGranted) {
    console.warn('Notification permission not granted');
    return;
  }

  // Listen for notification events from the Rust service
  await listen<NotificationPayload>('notification-sent', async (event) => {
    const notification = event.payload;
    
    console.log('Received notification:', notification);
    
    // Show the notification using Tauri's plugin
    await sendNotification({
      title: notification.title,
      body: notification.body,
    });
    
    // Handle custom data if present
    if (notification.data) {
      handleCustomNotificationData(notification.data);
    }
  });
  
  console.log('Mobile notification handler initialized');
}

function handleCustomNotificationData(data: Record<string, any>) {
  // Handle your custom notification data here
  console.log('Custom notification data:', data);
  
  // Example: Navigate to a specific page
  if (data.action_url) {
    // router.push(data.action_url);
  }
  
  // Example: Update app state
  if (data.meeting_id) {
    // showMeetingDetails(data.meeting_id);
  }
}
```

### 3. Initialize in Your App

In your main Vue/React component:

```vue
<script setup lang="ts">
import { onMounted } from 'vue';
import { initMobileNotifications } from './notification-handler';
import { invoke } from '@tauri-apps/api/core';

onMounted(async () => {
  // Initialize the mobile notification handler
  await initMobileNotifications();
  
  // The background service starts automatically
  // Verify it's running
  const response = await invoke('is_service_running');
  console.log('Background service running:', response.data);
});
</script>
```

## Using the Service on Mobile

### Schedule a Notification

```typescript
import { invoke } from '@tauri-apps/api/core';

// Schedule for 30 minutes from now
const scheduledTime = new Date();
scheduledTime.setMinutes(scheduledTime.getMinutes() + 30);

await invoke('schedule_notification', {
  input: {
    title: "Reminder",
    body: "Time to check your tasks!",
    scheduled_time: scheduledTime.toISOString(),
    repeat_interval_seconds: null,
    data: {
      type: "reminder",
      priority: "high"
    }
  }
});
```

### Immediate Notification

```typescript
await invoke('send_immediate_notification', {
  input: {
    title: "New Message",
    body: "You have a new message from John",
    data: {
      message_id: "123",
      sender: "John"
    }
  }
});
```

### Repeating Notification (e.g., Daily)

```typescript
// Start tomorrow at 9 AM, repeat daily
const tomorrow = new Date();
tomorrow.setDate(tomorrow.getDate() + 1);
tomorrow.setHours(9, 0, 0, 0);

await invoke('schedule_repeating_notification', {
  input: {
    title: "Good Morning!",
    body: "Start your day with positivity",
    scheduled_time: tomorrow.toISOString(),
    repeat_interval_seconds: 86400, // 24 hours
    data: {
      type: "daily_motivation"
    }
  }
});
```

## Complete Vue Component Example

```vue
<template>
  <div class="notification-demo">
    <h2>Mobile Notification Demo</h2>
    
    <div class="status">
      <p>Service Status: {{ serviceRunning ? '✅ Running' : '❌ Stopped' }}</p>
      <p>Scheduled: {{ notificationCount }}</p>
    </div>
    
    <div class="actions">
      <button @click="sendNow">Send Notification Now</button>
      <button @click="scheduleIn1Min">Schedule for 1 Minute</button>
      <button @click="setupHourlyReminder">Hourly Reminder</button>
      <button @click="clearAll">Clear All</button>
    </div>
    
    <div class="scheduled-list">
      <h3>Scheduled Notifications</h3>
      <ul>
        <li v-for="notif in scheduledNotifications" :key="notif.id">
          <strong>{{ notif.title }}</strong><br>
          {{ notif.body }}<br>
          <small>{{ formatTime(notif.scheduled_time) }}</small>
          <button @click="cancel(notif.id)">Cancel</button>
        </li>
      </ul>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { initMobileNotifications } from './notification-handler';

const serviceRunning = ref(false);
const notificationCount = ref(0);
const scheduledNotifications = ref([]);

onMounted(async () => {
  await initMobileNotifications();
  await checkStatus();
  await loadScheduled();
});

async function checkStatus() {
  const response = await invoke('is_service_running');
  serviceRunning.value = response.data;
}

async function loadScheduled() {
  const response = await invoke('get_scheduled_notifications');
  scheduledNotifications.value = response.data || [];
  
  const countResponse = await invoke('get_notification_count');
  notificationCount.value = countResponse.data || 0;
}

async function sendNow() {
  await invoke('send_immediate_notification', {
    input: {
      title: "Test Notification",
      body: "This appears immediately!",
      data: { test: true }
    }
  });
  alert('Notification sent!');
  await loadScheduled();
}

async function scheduleIn1Min() {
  const time = new Date();
  time.setMinutes(time.getMinutes() + 1);
  
  await invoke('schedule_notification', {
    input: {
      title: "1-Minute Reminder",
      body: "This was scheduled 1 minute ago",
      scheduled_time: time.toISOString(),
      repeat_interval_seconds: null,
      data: { type: "test" }
    }
  });
  alert('Notification scheduled for 1 minute!');
  await loadScheduled();
}

async function setupHourlyReminder() {
  const time = new Date();
  time.setHours(time.getHours() + 1);
  
  await invoke('schedule_repeating_notification', {
    input: {
      title: "Hourly Reminder",
      body: "Time to stay hydrated! 💧",
      scheduled_time: time.toISOString(),
      repeat_interval_seconds: 3600, // Every hour
      data: { type: "health" }
    }
  });
  alert('Hourly reminder set up!');
  await loadScheduled();
}

async function cancel(id: string) {
  await invoke('cancel_notification', { notificationId: id });
  await loadScheduled();
}

async function clearAll() {
  await invoke('clear_all_notifications');
  await loadScheduled();
}

function formatTime(isoString: string | null) {
  if (!isoString) return 'Immediate';
  return new Date(isoString).toLocaleString();
}
</script>

<style scoped>
.notification-demo {
  padding: 20px;
}

.status {
  background: #f0f0f0;
  padding: 15px;
  border-radius: 8px;
  margin: 15px 0;
}

.actions button {
  margin: 5px;
  padding: 10px 15px;
  background: #007bff;
  color: white;
  border: none;
  border-radius: 5px;
  cursor: pointer;
}

.actions button:active {
  background: #0056b3;
}

.scheduled-list {
  margin-top: 20px;
}

.scheduled-list ul {
  list-style: none;
  padding: 0;
}

.scheduled-list li {
  background: #fff;
  border: 1px solid #ddd;
  padding: 10px;
  margin: 5px 0;
  border-radius: 5px;
}

.scheduled-list button {
  margin-top: 5px;
  padding: 5px 10px;
  background: #dc3545;
  color: white;
  border: none;
  border-radius: 3px;
}
</style>
```

## iOS-Specific Notes

### Permissions

iOS requires explicit permission for notifications. The `requestPermission()` call handles this. The first time your app shows a notification, iOS will prompt the user.

### Background Execution

The Rust service runs in the background as long as the app is active. iOS may suspend background tasks when the app is completely closed. For true background notifications on iOS, consider:

1. Using the service while the app is in foreground/background
2. For completely closed app notifications, use iOS's native push notification system
3. The service is perfect for in-app scheduled notifications

### Testing on iOS Simulator

```bash
# Build and run on iOS simulator
cargo tauri ios dev
```

The app will open in the simulator, and notifications will appear as iOS native notifications.

## Android-Specific Notes

### Permissions

Android also requires notification permissions. The same `requestPermission()` call works on Android.

### Background Service

On Android, the service can run more persistently in the background. Consider using Android's foreground service if you need guaranteed background execution.

### Testing on Android

```bash
# Build and run on Android
cargo tauri android dev
```

## Best Practices for Mobile

1. **Request Permissions Early**: Ask for notification permissions when the app starts
2. **Handle Permission Denial**: Gracefully handle when users deny permissions
3. **Battery Optimization**: The 1-second check interval is reasonable for mobile
4. **Clear on App Close**: Consider clearing scheduled notifications when appropriate
5. **Persist State**: If needed, save notification schedules to storage for app restarts

## Troubleshooting

### Notifications Not Appearing on iOS

1. Check if permissions are granted:
   ```typescript
   const granted = await isPermissionGranted();
   console.log('Permission granted:', granted);
   ```

2. Check if the event listener is set up:
   ```typescript
   await listen('notification-sent', (event) => {
     console.log('Event received!', event);
   });
   ```

3. Verify the service is running:
   ```typescript
   const response = await invoke('is_service_running');
   console.log('Service running:', response.data);
   ```

### Notifications Not Appearing on Android

Same troubleshooting steps as iOS, plus:

1. Check Android's notification settings for your app
2. Ensure battery optimization isn't killing the service
3. Test with the app in foreground first

## Summary

The background notification service is fully functional on iOS and Android. The Rust backend schedules and manages notifications, while your frontend listens for events and displays them using Tauri's native notification plugin. This approach gives you full control over notification scheduling without relying on external push notification services.
