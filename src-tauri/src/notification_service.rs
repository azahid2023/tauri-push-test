use chrono::{DateTime, Utc};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use uuid::Uuid;

/// Represents a scheduled notification with its payload
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationPayload {
    pub id: String,
    pub title: String,
    pub body: String,
    pub scheduled_time: Option<DateTime<Utc>>,
    pub repeat_interval_seconds: Option<u64>,
    pub data: Option<serde_json::Value>, // Custom data payload
    #[serde(skip)]
    pub created_at: DateTime<Utc>,
}

impl NotificationPayload {
    pub fn new(
        title: String,
        body: String,
        scheduled_time: Option<DateTime<Utc>>,
        repeat_interval_seconds: Option<u64>,
        data: Option<serde_json::Value>,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            title,
            body,
            scheduled_time,
            repeat_interval_seconds,
            data,
            created_at: Utc::now(),
        }
    }
}

/// The background notification service that runs continuously
pub struct NotificationService {
    notifications: Arc<RwLock<Vec<NotificationPayload>>>,
    app_handle: AppHandle,
    is_running: Arc<RwLock<bool>>,
}

impl NotificationService {
    pub fn new(app_handle: AppHandle) -> Self {
        Self {
            notifications: Arc::new(RwLock::new(Vec::new())),
            app_handle,
            is_running: Arc::new(RwLock::new(false)),
        }
    }

    /// Start the background service
    pub fn start(&self) {
        let mut is_running = self.is_running.write();
        if *is_running {
            println!("Notification service is already running");
            return;
        }
        *is_running = true;
        drop(is_running);

        let notifications = Arc::clone(&self.notifications);
        let app_handle = self.app_handle.clone();
        let is_running = Arc::clone(&self.is_running);

        // Spawn the background task
        tauri::async_runtime::spawn(async move {
            println!("Notification service started");
            
            while *is_running.read() {
                let now = Utc::now();
                
                // Collect notifications to send (copy data, release lock quickly)
                let notifications_to_send: Vec<NotificationPayload> = {
                    let mut notifications_guard = notifications.write();
                    let mut to_remove = Vec::new();
                    let mut to_send = Vec::new();

                    for (idx, notification) in notifications_guard.iter().enumerate() {
                        // Check if notification should be sent
                        let should_send = if let Some(scheduled_time) = notification.scheduled_time {
                            now >= scheduled_time
                        } else {
                            true // Send immediately if no scheduled time
                        };

                        if should_send {
                            to_send.push(notification.clone());

                            // If it's a repeating notification, reschedule it
                            if let Some(interval) = notification.repeat_interval_seconds {
                                let mut updated_notification = notification.clone();
                                updated_notification.scheduled_time = Some(
                                    now + chrono::Duration::seconds(interval as i64)
                                );
                                to_remove.push((idx, Some(updated_notification)));
                            } else {
                                to_remove.push((idx, None));
                            }
                        }
                    }

                    // Remove sent notifications and reschedule repeating ones
                    // Sort in reverse to maintain correct indices while removing
                    to_remove.sort_by(|a, b| b.0.cmp(&a.0));
                    for (idx, rescheduled) in to_remove {
                        notifications_guard.remove(idx);
                        if let Some(notification) = rescheduled {
                            notifications_guard.push(notification);
                        }
                    }

                    to_send
                }; // Lock is dropped here
                
                // Now send notifications outside the lock
                for notification in notifications_to_send {
                    if let Err(e) = Self::send_notification(&app_handle, &notification).await {
                        eprintln!("Failed to send notification: {}", e);
                    }
                }

                // Sleep for a short interval before checking again
                tokio::time::sleep(Duration::from_secs(1)).await;
            }

            println!("Notification service stopped");
        });
    }

    /// Stop the background service
    pub fn stop(&self) {
        let mut is_running = self.is_running.write();
        *is_running = false;
    }

    /// Check if the service is running
    pub fn is_running(&self) -> bool {
        *self.is_running.read()
    }

    /// Schedule a new notification
    pub fn schedule_notification(&self, notification: NotificationPayload) -> String {
        let id = notification.id.clone();
        let mut notifications = self.notifications.write();
        notifications.push(notification);
        println!("Scheduled notification with ID: {}", id);
        id
    }

    /// Cancel a scheduled notification by ID
    pub fn cancel_notification(&self, id: &str) -> bool {
        let mut notifications = self.notifications.write();
        if let Some(pos) = notifications.iter().position(|n| n.id == id) {
            notifications.remove(pos);
            println!("Cancelled notification with ID: {}", id);
            true
        } else {
            false
        }
    }

    /// Get all scheduled notifications
    pub fn get_scheduled_notifications(&self) -> Vec<NotificationPayload> {
        self.notifications.read().clone()
    }

    /// Clear all scheduled notifications
    pub fn clear_all_notifications(&self) {
        let mut notifications = self.notifications.write();
        notifications.clear();
        println!("Cleared all scheduled notifications");
    }

    /// Send a notification using native system notifications
    async fn send_notification(
        app_handle: &AppHandle,
        notification: &NotificationPayload,
    ) -> Result<(), String> {
        println!(
            "Sending notification: {} - {}",
            notification.title, notification.body
        );

        // Send notification using notify-rust for desktop platforms only
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            notify_rust::Notification::new()
                .summary(&notification.title)
                .body(&notification.body)
                .show()
                .map_err(|e| format!("Failed to show notification: {}", e))?;
        }

        // For Android/iOS, emit an event that the frontend can handle
        // The frontend should listen to this event and use Tauri's notification plugin
        app_handle
            .emit("notification-sent", notification)
            .map_err(|e| format!("Failed to emit event: {}", e))?;

        Ok(())
    }
}
