use crate::notification_service::{NotificationPayload, NotificationService};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tauri::State;

/// Input structure for scheduling notifications from the frontend
#[derive(Debug, Deserialize)]
pub struct ScheduleNotificationInput {
    pub title: String,
    pub body: String,
    pub scheduled_time: Option<String>, // ISO 8601 format
    pub repeat_interval_seconds: Option<u64>,
    pub data: Option<serde_json::Value>,
}

/// Response structure for API calls
#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn error(error: String) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(error),
        }
    }
}

/// Start the notification service
#[tauri::command]
pub fn start_notification_service(
    service: State<NotificationService>,
) -> ApiResponse<String> {
    service.start();
    ApiResponse::success("Notification service started".to_string())
}

/// Stop the notification service
#[tauri::command]
pub fn stop_notification_service(
    service: State<NotificationService>,
) -> ApiResponse<String> {
    service.stop();
    ApiResponse::success("Notification service stopped".to_string())
}

/// Check if the notification service is running
#[tauri::command]
pub fn is_service_running(
    service: State<NotificationService>,
) -> ApiResponse<bool> {
    let is_running = service.is_running();
    ApiResponse::success(is_running)
}

/// Schedule a notification with a payload
/// 
/// # Example Input Payload:
/// ```json
/// {
///   "title": "Meeting Reminder",
///   "body": "Team meeting starts in 5 minutes",
///   "scheduled_time": "2026-02-12T16:30:00Z",
///   "repeat_interval_seconds": null,
///   "data": {
///     "meeting_id": "12345",
///     "room": "Conference A",
///     "priority": "high"
///   }
/// }
/// ```
#[tauri::command]
pub fn schedule_notification(
    service: State<NotificationService>,
    input: ScheduleNotificationInput,
) -> ApiResponse<String> {
    // Parse the scheduled time if provided
    let scheduled_time = if let Some(time_str) = input.scheduled_time {
        match DateTime::parse_from_rfc3339(&time_str) {
            Ok(dt) => Some(dt.with_timezone(&Utc)),
            Err(e) => {
                return ApiResponse::error(format!("Invalid scheduled_time format: {}", e));
            }
        }
    } else {
        None
    };

    // Create the notification payload
    let notification = NotificationPayload::new(
        input.title,
        input.body,
        scheduled_time,
        input.repeat_interval_seconds,
        input.data,
    );

    // Schedule the notification
    let id = service.schedule_notification(notification);
    
    ApiResponse::success(id)
}

/// Send an immediate notification (no scheduling)
/// 
/// # Example Input Payload:
/// ```json
/// {
///   "title": "Alert",
///   "body": "This is an immediate notification",
///   "scheduled_time": null,
///   "repeat_interval_seconds": null,
///   "data": {
///     "type": "alert",
///     "timestamp": "2026-02-12T11:00:00Z"
///   }
/// }
/// ```
#[tauri::command]
pub fn send_immediate_notification(
    service: State<NotificationService>,
    input: ScheduleNotificationInput,
) -> ApiResponse<String> {
    // Create notification with no scheduled time (will be sent immediately)
    let notification = NotificationPayload::new(
        input.title,
        input.body,
        None, // No scheduled time means immediate
        None, // No repeat
        input.data,
    );

    let id = service.schedule_notification(notification);
    
    ApiResponse::success(id)
}

/// Schedule a repeating notification
/// 
/// # Example Input Payload:
/// ```json
/// {
///   "title": "Daily Reminder",
///   "body": "Time to check your tasks",
///   "scheduled_time": "2026-02-12T09:00:00Z",
///   "repeat_interval_seconds": 86400,
///   "data": {
///     "reminder_type": "daily",
///     "category": "productivity"
///   }
/// }
/// ```
#[tauri::command]
pub fn schedule_repeating_notification(
    service: State<NotificationService>,
    input: ScheduleNotificationInput,
) -> ApiResponse<String> {
    if input.repeat_interval_seconds.is_none() {
        return ApiResponse::error("repeat_interval_seconds is required for repeating notifications".to_string());
    }

    let scheduled_time = if let Some(time_str) = input.scheduled_time {
        match DateTime::parse_from_rfc3339(&time_str) {
            Ok(dt) => Some(dt.with_timezone(&Utc)),
            Err(e) => {
                return ApiResponse::error(format!("Invalid scheduled_time format: {}", e));
            }
        }
    } else {
        Some(Utc::now()) // Start immediately if no time provided
    };

    let notification = NotificationPayload::new(
        input.title,
        input.body,
        scheduled_time,
        input.repeat_interval_seconds,
        input.data,
    );

    let id = service.schedule_notification(notification);
    
    ApiResponse::success(id)
}

/// Cancel a scheduled notification by ID
#[tauri::command]
pub fn cancel_notification(
    service: State<NotificationService>,
    notification_id: String,
) -> ApiResponse<bool> {
    let cancelled = service.cancel_notification(&notification_id);
    if cancelled {
        ApiResponse::success(true)
    } else {
        ApiResponse::error("Notification not found".to_string())
    }
}

/// Get all scheduled notifications
#[tauri::command]
pub fn get_scheduled_notifications(
    service: State<NotificationService>,
) -> ApiResponse<Vec<NotificationPayload>> {
    let notifications = service.get_scheduled_notifications();
    ApiResponse::success(notifications)
}

/// Clear all scheduled notifications
#[tauri::command]
pub fn clear_all_notifications(
    service: State<NotificationService>,
) -> ApiResponse<String> {
    service.clear_all_notifications();
    ApiResponse::success("All notifications cleared".to_string())
}

/// Get the count of scheduled notifications
#[tauri::command]
pub fn get_notification_count(
    service: State<NotificationService>,
) -> ApiResponse<usize> {
    let count = service.get_scheduled_notifications().len();
    ApiResponse::success(count)
}
