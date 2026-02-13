# Background Notification Service Guide

## Overview

This Tauri application includes a custom background notification service that runs continuously like a cron job but with more flexibility. It allows you to schedule and send notifications to iOS and Android applications without relying on FCM or push notification services.

## Features

- ✅ **Continuous Background Service**: Runs independently in the background
- ✅ **Scheduled Notifications**: Schedule notifications for specific times
- ✅ **Repeating Notifications**: Set up recurring notifications with custom intervals
- ✅ **Immediate Notifications**: Send notifications instantly
- ✅ **Custom Payloads**: Attach custom JSON data to notifications
- ✅ **Full Control**: Start, stop, and manage the service programmatically
- ✅ **Cross-Platform**: Works on iOS, Android, and desktop

## Architecture

The service consists of three main components:

1. **NotificationService** (`src-tauri/src/notification_service.rs`): Core background service that manages and dispatches notifications
2. **Commands** (`src-tauri/src/commands.rs`): Tauri commands that expose the service API to the frontend
3. **Integration** (`src-tauri/src/main.rs`): Service initialization and setup

## Available Commands

### 1. Start Notification Service
```javascript
import { invoke } from '@tauri-apps/api/core';

await invoke('start_notification_service');
```

### 2. Stop Notification Service
```javascript
await invoke('stop_notification_service');
```

### 3. Check Service Status
```javascript
const response = await invoke('is_service_running');
console.log('Service running:', response.data); // true or false
```

### 4. Schedule a Notification
```javascript
await invoke('schedule_notification', {
  input: {
    title: 'Meeting Reminder',
    body: 'Team meeting starts in 5 minutes',
    scheduled_time: '2026-02-12T16:30:00Z', // ISO 8601 format
    repeat_interval_seconds: null,
    data: {
      meeting_id: '12345',
      room: 'Conference A',
      priority: 'high'
    }
  }
});
```

### 5. Send Immediate Notification
```javascript
await invoke('send_immediate_notification', {
  input: {
    title: 'Alert',
    body: 'This is an immediate notification',
    scheduled_time: null,
    repeat_interval_seconds: null,
    data: {
      type: 'alert',
      timestamp: new Date().toISOString()
    }
  }
});
```

### 6. Schedule Repeating Notification
```javascript
await invoke('schedule_repeating_notification', {
  input: {
    title: 'Daily Reminder',
    body: 'Time to check your tasks',
    scheduled_time: '2026-02-12T09:00:00Z',
    repeat_interval_seconds: 86400, // 24 hours
    data: {
      reminder_type: 'daily',
      category: 'productivity'
    }
  }
});
```

### 7. Cancel a Notification
```javascript
const notificationId = 'uuid-of-notification';
await invoke('cancel_notification', {
  notificationId: notificationId
});
```

### 8. Get All Scheduled Notifications
```javascript
const response = await invoke('get_scheduled_notifications');
console.log('Scheduled notifications:', response.data);
```

### 9. Clear All Notifications
```javascript
await invoke('clear_all_notifications');
```

### 10. Get Notification Count
```javascript
const response = await invoke('get_notification_count');
console.log('Total scheduled:', response.data);
```

## Payload Structure

### Input Payload
```typescript
interface ScheduleNotificationInput {
  title: string;                      // Notification title
  body: string;                       // Notification body/message
  scheduled_time?: string | null;     // ISO 8601 format (e.g., "2026-02-12T16:30:00Z")
  repeat_interval_seconds?: number | null; // Repeat interval in seconds
  data?: any;                         // Custom JSON data
}
```

### Response Structure
```typescript
interface ApiResponse<T> {
  success: boolean;
  data?: T;
  error?: string;
}
```

## Usage Examples

### Example 1: Simple Immediate Notification
```javascript
import { invoke } from '@tauri-apps/api/core';

async function sendQuickNotification() {
  try {
    const response = await invoke('send_immediate_notification', {
      input: {
        title: 'Hello!',
        body: 'This notification appears immediately',
        scheduled_time: null,
        repeat_interval_seconds: null,
        data: null
      }
    });
    
    if (response.success) {
      console.log('Notification sent! ID:', response.data);
    }
  } catch (error) {
    console.error('Failed to send notification:', error);
  }
}
```

### Example 2: Schedule Notification for Future
```javascript
async function scheduleReminder() {
  // Schedule for 30 minutes from now
  const scheduledTime = new Date();
  scheduledTime.setMinutes(scheduledTime.getMinutes() + 30);
  
  const response = await invoke('schedule_notification', {
    input: {
      title: 'Workout Time',
      body: 'Time for your daily workout!',
      scheduled_time: scheduledTime.toISOString(),
      repeat_interval_seconds: null,
      data: {
        activity: 'workout',
        duration: 30
      }
    }
  });
  
  console.log('Scheduled notification ID:', response.data);
  return response.data; // Save this ID to cancel later if needed
}
```

### Example 3: Hourly Repeating Notification
```javascript
async function setupHourlyReminder() {
  const response = await invoke('schedule_repeating_notification', {
    input: {
      title: 'Hydration Reminder',
      body: 'Time to drink water! 💧',
      scheduled_time: new Date().toISOString(), // Start now
      repeat_interval_seconds: 3600, // Every hour (3600 seconds)
      data: {
        type: 'health',
        action: 'drink_water'
      }
    }
  });
  
  return response.data; // Notification ID
}
```

### Example 4: Daily Notification at Specific Time
```javascript
async function setupDailyMorningNotification() {
  // Set for tomorrow at 9:00 AM
  const tomorrow = new Date();
  tomorrow.setDate(tomorrow.getDate() + 1);
  tomorrow.setHours(9, 0, 0, 0);
  
  const response = await invoke('schedule_repeating_notification', {
    input: {
      title: 'Good Morning!',
      body: 'Start your day with a positive mindset',
      scheduled_time: tomorrow.toISOString(),
      repeat_interval_seconds: 86400, // Daily (24 hours)
      data: {
        category: 'motivation',
        time: 'morning'
      }
    }
  });
  
  return response.data;
}
```

### Example 5: Managing Notifications
```javascript
async function manageNotifications() {
  // Get all scheduled notifications
  const allNotifs = await invoke('get_scheduled_notifications');
  console.log('All scheduled:', allNotifs.data);
  
  // Get count
  const count = await invoke('get_notification_count');
  console.log('Total notifications:', count.data);
  
  // Cancel a specific notification
  const notificationId = allNotifs.data[0]?.id;
  if (notificationId) {
    await invoke('cancel_notification', {
      notificationId: notificationId
    });
  }
  
  // Clear all
  await invoke('clear_all_notifications');
}
```

### Example 6: Complete Vue Component
```vue
<template>
  <div class="notification-manager">
    <h2>Notification Service</h2>
    
    <div class="controls">
      <button @click="startService">Start Service</button>
      <button @click="stopService">Stop Service</button>
      <button @click="checkStatus">Check Status</button>
    </div>
    
    <div class="notification-form">
      <h3>Send Notification</h3>
      <input v-model="title" placeholder="Title" />
      <input v-model="body" placeholder="Message" />
      <input v-model="customData" placeholder='Custom Data (JSON)' />
      <button @click="sendImmediate">Send Now</button>
      <button @click="scheduleFor30Min">Schedule for 30 min</button>
    </div>
    
    <div class="scheduled-list">
      <h3>Scheduled Notifications ({{ notificationCount }})</h3>
      <button @click="loadScheduled">Refresh List</button>
      <button @click="clearAll">Clear All</button>
      <ul>
        <li v-for="notif in scheduledNotifications" :key="notif.id">
          {{ notif.title }} - {{ notif.body }}
          <button @click="cancelNotification(notif.id)">Cancel</button>
        </li>
      </ul>
    </div>
    
    <div class="status">
      Service Status: {{ serviceRunning ? '✅ Running' : '❌ Stopped' }}
    </div>
  </div>
</template>

<script setup>
import { ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';

const title = ref('Test Notification');
const body = ref('This is a test message');
const customData = ref('{"key": "value"}');
const serviceRunning = ref(false);
const scheduledNotifications = ref([]);
const notificationCount = ref(0);

async function startService() {
  const response = await invoke('start_notification_service');
  if (response.success) {
    alert('Service started!');
    await checkStatus();
  }
}

async function stopService() {
  const response = await invoke('stop_notification_service');
  if (response.success) {
    alert('Service stopped!');
    await checkStatus();
  }
}

async function checkStatus() {
  const response = await invoke('is_service_running');
  serviceRunning.value = response.data;
}

async function sendImmediate() {
  try {
    const data = customData.value ? JSON.parse(customData.value) : null;
    const response = await invoke('send_immediate_notification', {
      input: {
        title: title.value,
        body: body.value,
        scheduled_time: null,
        repeat_interval_seconds: null,
        data: data
      }
    });
    
    if (response.success) {
      alert('Notification sent! ID: ' + response.data);
      await loadScheduled();
    }
  } catch (error) {
    alert('Error: ' + error);
  }
}

async function scheduleFor30Min() {
  const scheduledTime = new Date();
  scheduledTime.setMinutes(scheduledTime.getMinutes() + 30);
  
  try {
    const data = customData.value ? JSON.parse(customData.value) : null;
    const response = await invoke('schedule_notification', {
      input: {
        title: title.value,
        body: body.value,
        scheduled_time: scheduledTime.toISOString(),
        repeat_interval_seconds: null,
        data: data
      }
    });
    
    if (response.success) {
      alert('Notification scheduled! ID: ' + response.data);
      await loadScheduled();
    }
  } catch (error) {
    alert('Error: ' + error);
  }
}

async function loadScheduled() {
  const response = await invoke('get_scheduled_notifications');
  if (response.success) {
    scheduledNotifications.value = response.data;
  }
  
  const countResponse = await invoke('get_notification_count');
  if (countResponse.success) {
    notificationCount.value = countResponse.data;
  }
}

async function cancelNotification(id) {
  const response = await invoke('cancel_notification', {
    notificationId: id
  });
  
  if (response.success) {
    alert('Notification cancelled!');
    await loadScheduled();
  }
}

async function clearAll() {
  const response = await invoke('clear_all_notifications');
  if (response.success) {
    alert('All notifications cleared!');
    await loadScheduled();
  }
}

// Initialize
checkStatus();
loadScheduled();
</script>

<style scoped>
.notification-manager {
  padding: 20px;
}

.controls, .notification-form, .scheduled-list {
  margin: 20px 0;
  padding: 15px;
  border: 1px solid #ccc;
  border-radius: 8px;
}

button {
  margin: 5px;
  padding: 8px 15px;
  cursor: pointer;
}

input {
  display: block;
  margin: 10px 0;
  padding: 8px;
  width: 300px;
}

.status {
  margin-top: 20px;
  font-weight: bold;
  font-size: 18px;
}
</style>
```

## Time Format Reference

All scheduled times must be in ISO 8601 format:
- `2026-02-12T16:30:00Z` - UTC time
- `2026-02-12T16:30:00+05:00` - With timezone offset

JavaScript example:
```javascript
const now = new Date();
const isoString = now.toISOString(); // "2026-02-12T11:00:00.000Z"
```

## Repeat Interval Examples

Common intervals in seconds:
- **1 minute**: `60`
- **5 minutes**: `300`
- **15 minutes**: `900`
- **30 minutes**: `1800`
- **1 hour**: `3600`
- **6 hours**: `21600`
- **12 hours**: `43200`
- **24 hours (daily)**: `86400`
- **1 week**: `604800`

## Event Listening

The service emits events when notifications are sent:

```javascript
import { listen } from '@tauri-apps/api/event';

const unlisten = await listen('notification-sent', (event) => {
  console.log('Notification sent:', event.payload);
  // event.payload contains the NotificationPayload object
});

// Later, to stop listening:
unlisten();
```

## Important Notes

1. **Auto-start**: The service starts automatically when the app launches
2. **Background Processing**: Checks for due notifications every second
3. **Persistence**: Notifications are stored in memory and cleared when the app closes
4. **Platform Support**: Works on iOS, Android, macOS, Windows, and Linux
5. **No FCM Required**: Uses native Tauri notifications, no external services needed

## Troubleshooting

### Notifications not appearing?
- Check if the service is running: `invoke('is_service_running')`
- Verify notification permissions are granted on mobile devices
- Check console logs for errors

### Service not starting?
- Ensure all dependencies are installed: `cargo build`
- Check for Rust compilation errors
- Verify Tauri configuration is correct

### Scheduled time not working?
- Ensure time is in ISO 8601 format
- Use UTC time or include timezone offset
- Check that scheduled_time is in the future

## Building the Project

```bash
# Install dependencies
npm install

# Build Rust code
cd src-tauri
cargo build

# Run development
npm run tauri dev

# Build for production
npm run tauri build
```

## Next Steps

1. Test the service with immediate notifications
2. Schedule a notification for a few seconds in the future
3. Set up a repeating notification
4. Monitor the console logs for service activity
5. Implement custom notification handling in your frontend

## Support

For issues or questions, check:
- Tauri Documentation: https://tauri.app
- Tauri Notifications Plugin: https://github.com/tauri-apps/plugins-workspace/tree/v2/plugins/notification
