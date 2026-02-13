/**
 * TypeScript/JavaScript API for the Notification Service
 * 
 * This file provides a typed interface to interact with the Rust notification service
 */

import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

// ==================== Type Definitions ====================

export interface ScheduleNotificationInput {
  title: string;
  body: string;
  scheduled_time?: string | null;
  repeat_interval_seconds?: number | null;
  data?: Record<string, any> | null;
}

export interface NotificationPayload {
  id: string;
  title: string;
  body: string;
  scheduled_time: string | null;
  repeat_interval_seconds: number | null;
  data: Record<string, any> | null;
  created_at: string;
}

export interface ApiResponse<T> {
  success: boolean;
  data?: T;
  error?: string;
}

// ==================== Service Control ====================

/**
 * Start the background notification service
 */
export async function startNotificationService(): Promise<ApiResponse<string>> {
  return await invoke('start_notification_service');
}

/**
 * Stop the background notification service
 */
export async function stopNotificationService(): Promise<ApiResponse<string>> {
  return await invoke('stop_notification_service');
}

/**
 * Check if the notification service is currently running
 */
export async function isServiceRunning(): Promise<boolean> {
  const response = await invoke<ApiResponse<boolean>>('is_service_running');
  return response.data ?? false;
}

// ==================== Notification Scheduling ====================

/**
 * Schedule a notification to be sent at a specific time
 * 
 * @param input - Notification configuration
 * @returns The ID of the scheduled notification
 * 
 * @example
 * ```typescript
 * const notificationId = await scheduleNotification({
 *   title: "Meeting Reminder",
 *   body: "Team meeting in 5 minutes",
 *   scheduled_time: "2026-02-12T16:30:00Z",
 *   data: { meeting_id: "123" }
 * });
 * ```
 */
export async function scheduleNotification(
  input: ScheduleNotificationInput
): Promise<string> {
  const response = await invoke<ApiResponse<string>>('schedule_notification', { input });
  if (!response.success || !response.data) {
    throw new Error(response.error || 'Failed to schedule notification');
  }
  return response.data;
}

/**
 * Send an immediate notification (appears right away)
 * 
 * @param input - Notification configuration
 * @returns The ID of the notification
 * 
 * @example
 * ```typescript
 * await sendImmediateNotification({
 *   title: "Alert",
 *   body: "Something important happened!",
 *   data: { type: "alert" }
 * });
 * ```
 */
export async function sendImmediateNotification(
  input: Omit<ScheduleNotificationInput, 'scheduled_time'>
): Promise<string> {
  const response = await invoke<ApiResponse<string>>('send_immediate_notification', { 
    input: { ...input, scheduled_time: null } 
  });
  if (!response.success || !response.data) {
    throw new Error(response.error || 'Failed to send notification');
  }
  return response.data;
}

/**
 * Schedule a repeating notification
 * 
 * @param input - Notification configuration with repeat interval
 * @returns The ID of the scheduled notification
 * 
 * @example
 * ```typescript
 * // Send notification every hour
 * await scheduleRepeatingNotification({
 *   title: "Hourly Reminder",
 *   body: "Time to stretch!",
 *   scheduled_time: new Date().toISOString(),
 *   repeat_interval_seconds: 3600,
 *   data: { type: "health" }
 * });
 * ```
 */
export async function scheduleRepeatingNotification(
  input: Required<Pick<ScheduleNotificationInput, 'repeat_interval_seconds'>> & 
        ScheduleNotificationInput
): Promise<string> {
  const response = await invoke<ApiResponse<string>>('schedule_repeating_notification', { input });
  if (!response.success || !response.data) {
    throw new Error(response.error || 'Failed to schedule repeating notification');
  }
  return response.data;
}

// ==================== Notification Management ====================

/**
 * Cancel a scheduled notification by its ID
 * 
 * @param notificationId - The ID of the notification to cancel
 * @returns true if cancelled successfully
 */
export async function cancelNotification(notificationId: string): Promise<boolean> {
  const response = await invoke<ApiResponse<boolean>>('cancel_notification', { notificationId });
  return response.success && response.data === true;
}

/**
 * Get all currently scheduled notifications
 */
export async function getScheduledNotifications(): Promise<NotificationPayload[]> {
  const response = await invoke<ApiResponse<NotificationPayload[]>>('get_scheduled_notifications');
  return response.data ?? [];
}

/**
 * Clear all scheduled notifications
 */
export async function clearAllNotifications(): Promise<void> {
  const response = await invoke<ApiResponse<string>>('clear_all_notifications');
  if (!response.success) {
    throw new Error(response.error || 'Failed to clear notifications');
  }
}

/**
 * Get the count of scheduled notifications
 */
export async function getNotificationCount(): Promise<number> {
  const response = await invoke<ApiResponse<number>>('get_notification_count');
  return response.data ?? 0;
}

// ==================== Event Listeners ====================

/**
 * Listen for notification-sent events
 * 
 * @param callback - Function to call when a notification is sent
 * @returns Unlisten function to stop listening
 * 
 * @example
 * ```typescript
 * const unlisten = await onNotificationSent((payload) => {
 *   console.log('Notification sent:', payload.title);
 * });
 * 
 * // Later, to stop listening:
 * unlisten();
 * ```
 */
export async function onNotificationSent(
  callback: (payload: NotificationPayload) => void
): Promise<UnlistenFn> {
  return await listen<NotificationPayload>('notification-sent', (event) => {
    callback(event.payload);
  });
}

// ==================== Helper Functions ====================

/**
 * Create a Date object for a specific time today
 * 
 * @param hours - Hour (0-23)
 * @param minutes - Minute (0-59)
 * @returns ISO string for the scheduled time
 */
export function createTimeToday(hours: number, minutes: number = 0): string {
  const date = new Date();
  date.setHours(hours, minutes, 0, 0);
  return date.toISOString();
}

/**
 * Create a Date object for a specific time tomorrow
 * 
 * @param hours - Hour (0-23)
 * @param minutes - Minute (0-59)
 * @returns ISO string for the scheduled time
 */
export function createTimeTomorrow(hours: number, minutes: number = 0): string {
  const date = new Date();
  date.setDate(date.getDate() + 1);
  date.setHours(hours, minutes, 0, 0);
  return date.toISOString();
}

/**
 * Create a Date object for X minutes from now
 * 
 * @param minutes - Number of minutes from now
 * @returns ISO string for the scheduled time
 */
export function createTimeFromNow(minutes: number): string {
  const date = new Date();
  date.setMinutes(date.getMinutes() + minutes);
  return date.toISOString();
}

/**
 * Common repeat intervals in seconds
 */
export const RepeatIntervals = {
  EVERY_MINUTE: 60,
  EVERY_5_MINUTES: 300,
  EVERY_15_MINUTES: 900,
  EVERY_30_MINUTES: 1800,
  EVERY_HOUR: 3600,
  EVERY_6_HOURS: 21600,
  EVERY_12_HOURS: 43200,
  DAILY: 86400,
  WEEKLY: 604800,
} as const;

// ==================== Example Usage ====================

/**
 * Example: Send a simple notification right now
 */
export async function exampleImmediateNotification() {
  const id = await sendImmediateNotification({
    title: "Hello!",
    body: "This notification appears immediately",
    data: { type: "example" }
  });
  console.log("Notification sent with ID:", id);
}

/**
 * Example: Schedule a notification for 30 minutes from now
 */
export async function exampleScheduledNotification() {
  const id = await scheduleNotification({
    title: "Reminder",
    body: "Your scheduled task is due",
    scheduled_time: createTimeFromNow(30),
    data: { task_id: "123" }
  });
  console.log("Notification scheduled with ID:", id);
}

/**
 * Example: Set up a daily morning notification
 */
export async function exampleDailyNotification() {
  const id = await scheduleRepeatingNotification({
    title: "Good Morning!",
    body: "Start your day with positivity",
    scheduled_time: createTimeTomorrow(9, 0), // 9:00 AM tomorrow
    repeat_interval_seconds: RepeatIntervals.DAILY,
    data: { type: "daily_reminder" }
  });
  console.log("Daily notification set up with ID:", id);
}

/**
 * Example: Set up an hourly water reminder
 */
export async function exampleHourlyReminder() {
  const id = await scheduleRepeatingNotification({
    title: "Hydration Reminder",
    body: "Time to drink water! 💧",
    scheduled_time: createTimeFromNow(60), // Start in 1 hour
    repeat_interval_seconds: RepeatIntervals.EVERY_HOUR,
    data: { type: "health" }
  });
  console.log("Hourly reminder set up with ID:", id);
}
