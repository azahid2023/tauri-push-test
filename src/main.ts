import { createApp } from "vue";
import App from "./App.vue";

createApp(App).mount("#app");
import {
  isPermissionGranted,
  requestPermission,
  sendNotification,
  registerForPushNotifications,
  onNotificationReceived,
  createChannel,
  Importance,
  Visibility,
  Schedule
} from "@choochmeque/tauri-plugin-notifications-api";

/* -------------------------------
   Permission helper
-------------------------------- */
async function ensurePermission(): Promise<boolean> {
  let granted = await isPermissionGranted();

  if (!granted) {
    const permission = await requestPermission();
    granted = permission === "granted";
  }

  return granted;
}

/* -------------------------------
   Local Notification
-------------------------------- */
export async function sendLocalNotification() {
  const granted = await ensurePermission();
  if (!granted) {
    alert("Notification permission denied");
    return;
  }

  await sendNotification({
    title: "Tauri Notification",
    body: "Local notification is working 🎉",
    channelId: "general", // REQUIRED for Android 8.0+
    autoCancel: true
  });
}

/* -------------------------------
   Scheduled Notification
-------------------------------- */
export async function sendScheduledNotification() {
  const granted = await ensurePermission();
  if (!granted) return;

  await sendNotification({
    title: "Scheduled Notification",
    body: "This appeared after 1 minute ⏰",
    channelId: "general", // REQUIRED for Android 8.0+
    schedule: Schedule.at(new Date(Date.now() + 60_000))
  });
}

/* -------------------------------
   Android Channel (Safe to call on iOS – ignored)
-------------------------------- */
export async function setupAndroidChannel() {
  await createChannel({
    id: "general",
    name: "General Notifications",
    description: "Default app notifications",
    importance: Importance.High,
    visibility: Visibility.Public,
    vibration: true,
    sound: "default"
  });
}

/* -------------------------------
   Push Notifications
-------------------------------- */
export async function registerPush() {
  const granted = await ensurePermission();
  if (!granted) return;

  const token = await registerForPushNotifications();
  console.log("📲 Push Token:", token);

  alert(`Push token:\n${token}`);
}

/* -------------------------------
   Foreground Push Listener
-------------------------------- */
onNotificationReceived((payload) => {
  console.log("🔔 Notification received:", payload);
});

/* -------------------------------
   Wire buttons
-------------------------------- */
window.addEventListener("DOMContentLoaded", async () => {
  await setupAndroidChannel();

  document
    .getElementById("localBtn")
    ?.addEventListener("click", sendLocalNotification);

  document
    .getElementById("scheduleBtn")
    ?.addEventListener("click", sendScheduledNotification);

  document
    .getElementById("pushBtn")
    ?.addEventListener("click", registerPush);
});
