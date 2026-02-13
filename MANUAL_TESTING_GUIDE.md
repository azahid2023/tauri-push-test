# Manual Testing Guide - iOS Simulator

## Your App is Now Ready to Test! 🎉

The app running in your iOS simulator (`cargo tauri ios dev`) now has a complete notification testing interface.

## What You'll See

The app now displays a **Notification Service Tester** interface with:

1. **Service Status** - Shows if the background service is running
2. **Quick Test Actions** - Four easy-to-use buttons
3. **Activity Log** - Real-time log of what's happening
4. **Scheduled Notifications List** - Shows all pending notifications
5. **Testing Instructions** - Built-in help

## How to Test - Step by Step

### Test 1: Immediate Notification ⚡
**What to do:**
1. Tap the **"📤 Send Now"** button
2. Look at the Activity Log - you should see "Notification sent"

**What happens:**
- The notification is sent immediately
- You'll see it in the iOS Notification Center
- The log will update with the event

**Note:** On iOS, notifications may only appear in the Notification Center when the app is in the background. Try pressing the Home button (Cmd+Shift+H in simulator) after tapping the button.

---

### Test 2: Scheduled Notification (10 seconds) ⏱️
**What to do:**
1. Tap the **"⏱️ Schedule 10s"** button
2. Watch the "Scheduled Notifications" section appear
3. Wait 10 seconds
4. Check the iOS Notification Center

**What happens:**
- A notification is scheduled for 10 seconds in the future
- It appears in the "Scheduled Notifications" list
- After 10 seconds, the log updates and the notification appears
- The notification is automatically removed from the list

---

### Test 3: Scheduled Notification (30 seconds) ⏰
**What to do:**
1. Tap the **"⏰ Schedule 30s"** button
2. You'll see it added to the scheduled list
3. Wait 30 seconds
4. Check the notification

**What happens:**
- Similar to Test 2, but with a 30-second delay
- Good for testing that scheduling works correctly

---

### Test 4: Repeating Notification (Every Minute) 🔁
**What to do:**
1. Tap the **"🔁 Repeat Every Min"** button
2. Wait 1 minute for the first notification
3. Wait another minute - you'll get another one!
4. Keep waiting - it repeats every minute

**What happens:**
- First notification appears after 1 minute
- Then repeats every minute automatically
- Badge shows "Every minute" in the scheduled list
- To stop it, tap the "Cancel" button on that notification

**Important:** Remember to cancel this after testing, or you'll keep getting notifications every minute!

---

### Test 5: Multiple Notifications 📚
**What to do:**
1. Tap "Schedule 10s"
2. Tap "Schedule 30s" 
3. Tap "Repeat Every Min"
4. Watch them all appear at different times!

**What happens:**
- All three notifications are scheduled
- You'll see 3 items in the "Scheduled Notifications" list
- They'll fire at their scheduled times
- The repeating one continues until cancelled

---

### Test 6: Cancel a Notification ❌
**What to do:**
1. Schedule any notification (10s or 30s)
2. Before it fires, tap the **"Cancel"** button next to it
3. Wait past the scheduled time

**What happens:**
- The notification is removed from the list
- It will NOT appear when the time comes
- The log shows it was cancelled

---

### Test 7: Clear All Notifications 🗑️
**What to do:**
1. Schedule multiple notifications
2. Tap the **"🗑️ Clear All"** button at the bottom

**What happens:**
- All scheduled notifications are immediately cancelled
- The list becomes empty
- The count goes to 0

---

## Understanding the Interface

### Service Status Card
- **✅ Running** = Background service is active (good!)
- **❌ Stopped** = Service not running (shouldn't happen, but you can check)
- **Scheduled Notifications: X** = How many notifications are waiting

### Activity Log
- Shows real-time events
- **[Time] Service status: Running ✅** = Service check
- **[Time] 📬 Notification sent: Title** = A notification was sent
- **[Time] ✅ Notification scheduled...** = A notification was scheduled
- **[Time] Loaded X scheduled...** = Refreshed the list

### Scheduled Notifications List
Each notification shows:
- **Title** and **Body** of the notification
- **Badge** - "Once" or "Every minute" etc.
- **Date/Time** when it will appear
- **Cancel Button** to remove it

## iOS Simulator Tips

### To See Notifications:
1. **Put app in background**: Press `Cmd + Shift + H` (Home button)
2. **Open Notification Center**: Swipe down from top of screen
3. **Or just wait**: Notifications appear as banners

### If Notifications Don't Appear:
1. Check the **Activity Log** - does it say "Notification sent"?
2. Open **Notification Center** manually (swipe down)
3. Check iOS Settings → Notifications → tauri-push-test (make sure they're allowed)
4. Try putting the app in background before the notification fires

### Common Simulator Actions:
- **Home Button**: `Cmd + Shift + H`
- **Lock Screen**: `Cmd + L`
- **Notification Center**: Swipe down from top
- **App Switcher**: Swipe up from bottom

## Expected Behavior

### ✅ Working Correctly If:
- Service Status shows "✅ Running"
- Scheduled count increases when you tap buttons
- Activity log updates with events
- Notifications appear at scheduled times
- Repeating notifications keep firing
- Cancel button removes notifications
- Clear All empties the list

### ❌ Something's Wrong If:
- Service Status shows "❌ Stopped"
- Buttons don't add to scheduled list
- No logs appear when tapping buttons
- Scheduled time passes but no notification
- Can't cancel notifications

## Testing Scenarios

### Quick Smoke Test (2 minutes)
1. Tap "Send Now" - verify log updates
2. Tap "Schedule 10s" - wait 10 seconds, check notification
3. Done! Basic functionality works.

### Full Test (5 minutes)
1. Send immediate notification
2. Schedule 10s notification
3. Schedule 30s notification  
4. Set up repeating (1 min)
5. Wait and verify all fire correctly
6. Cancel the repeating one
7. Clear all remaining
8. Verify list is empty

### Stress Test (Optional)
1. Tap "Schedule 10s" 5 times (creates 5 notifications)
2. Tap "Schedule 30s" 3 times
3. Add 2 repeating notifications
4. Watch them all fire!
5. Clear All when done

## Debugging

### Check Service Status:
```
Tap "Refresh Status" button in the status card
```

### View Console Logs:
The app prints logs to the console where you ran `cargo tauri ios dev`. Watch for:
```
Notification service started
Sending notification: Title - Body
Scheduled notification with ID: xxx
```

### If Nothing Works:
1. Stop the app (`Ctrl+C` in terminal)
2. Rebuild: `cargo tauri ios dev`
3. Wait for app to reload
4. Check that Service Status shows "Running"

## Success! 🎉

If you see:
- ✅ Service running
- ✅ Buttons add to scheduled list
- ✅ Notifications appear at scheduled times
- ✅ Activity log updates
- ✅ Notifications show in iOS Notification Center

**Then your notification service is working perfectly!**

## Next Steps

Once you've verified everything works:

1. **Integrate into your app** - Copy the invoke patterns from App.vue
2. **Customize notifications** - Change titles, bodies, add custom data
3. **Handle notification taps** - Add click handlers in your app
4. **Set up real schedules** - Daily reminders, appointment alerts, etc.

## Quick Reference

| Button | Action | Wait Time | Repeats |
|--------|--------|-----------|---------|
| 📤 Send Now | Immediate | 0s | No |
| ⏱️ Schedule 10s | Scheduled | 10s | No |
| ⏰ Schedule 30s | Scheduled | 30s | No |
| 🔁 Repeat Every Min | Scheduled | 60s | Yes (every 60s) |

---

**Happy Testing! 🚀**

Got questions? Check the other documentation files:
- [MOBILE_NOTIFICATION_GUIDE.md](MOBILE_NOTIFICATION_GUIDE.md) - Complete mobile guide
- [NOTIFICATION_SERVICE_GUIDE.md](NOTIFICATION_SERVICE_GUIDE.md) - Full API reference
- [IOS_BUILD_SUCCESS.md](IOS_BUILD_SUCCESS.md) - iOS build details
