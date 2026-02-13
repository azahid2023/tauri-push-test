# Tauri v2 Mobile Notification Fixes Applied

## ✅ Changes Applied

### 1. iOS Push Notification Entitlements Fixed
**File:** `src-tauri/gen/apple/tauri-push-test_iOS/tauri-push-test_iOS.entitlements`

**Status:** ✅ FIXED

Added required `aps-environment` entitlement for iOS push notifications:
```xml
<key>aps-environment</key>
<string>development</string>
```

**Action Required:** 
- For production builds, change to `<string>production</string>`
- Clean rebuild the iOS project in Xcode

---

### 2. Capabilities Schema Updated
**File:** `src-tauri/capabilities/default.json`

**Status:** ✅ FIXED

Changed schema from `desktop-schema.json` to `mobile-schema.json` and added granular notification permissions:
- `notifications:allow-is-permission-granted`
- `notifications:allow-request-permission`
- `notifications:allow-send`
- `notifications:allow-register-listener`
- `notifications:allow-create-channel`
- `notifications:allow-register-action-types`
- `notifications:allow-schedule`

---

### 3. Android Notification Channels Fixed
**File:** `src/main.ts`

**Status:** ✅ FIXED

Added `channelId: "general"` to both notification functions:
- `sendLocalNotification()` - line 43
- `sendScheduledNotification()` - line 57

This is **REQUIRED** for Android 8.0+ (API 26+). Without it, notifications are silently dropped.

---

### 4. Android Project Initialized
**Status:** ✅ COMPLETED

Successfully initialized Android project structure:
- Generated: `src-tauri/gen/android/`
- AndroidManifest.xml created
- Gradle build files configured
- Package: `com.example.notificationtest`

---

## 📋 Next Steps

### For Android Push Notifications:

1. **Add google-services.json**
   ```bash
   # Place your Firebase config file at:
   src-tauri/gen/android/app/google-services.json
   ```

2. **Configure Firebase in build.gradle** (if not auto-configured)
   The Android project may need FCM dependencies. Check `src-tauri/gen/android/app/build.gradle.kts`

3. **Test on real Android device**
   ```bash
   bun run tauri android dev
   # OR
   bun run tauri android build
   ```

### For iOS Push Notifications:

1. **Clean rebuild in Xcode**
   ```bash
   bun run tauri ios build
   ```
   OR open `src-tauri/gen/apple/tauri-push-test.xcodeproj` in Xcode and clean build.

2. **Verify entitlements are embedded**
   After building, check that the app includes push entitlements:
   ```bash
   codesign -d --entitlements :- path/to/build/tauri-push-test.app
   ```

3. **Configure APNs on your push service**
   - Upload APNs auth key or certificate to Firebase/OneSignal/etc.
   - Bundle ID must match: `com.example.notificationtest`

### Testing Checklist:

- [ ] **Local notifications** - Test with "Local Notification" button
- [ ] **Scheduled notifications** - Test with "Scheduled Notification" button
- [ ] **Permission request** - Verify permission dialog appears
- [ ] **Push registration** - Test "Register for Push" button, check console for token
- [ ] **Foreground push** - Send test push while app is open
- [ ] **Background push** - Send test push while app is backgrounded

---

## 🔍 Debugging Tips

### Check Logs:

**iOS:**
```bash
# View iOS device logs
xcrun simctl spawn booted log stream --predicate 'processImagePath contains "tauri-push-test"'
```

**Android:**
```bash
# View Android logs
adb logcat | grep -i notification
```

### Verify Configuration:

**iOS - Check actual entitlements:**
```bash
cd src-tauri/gen/apple/build/tauri-push-test_iOS.xcarchive/Products/Applications/
codesign -d --entitlements :- tauri-push-test.app
```

**Android - Check permissions in manifest:**
```bash
cat src-tauri/gen/android/app/src/main/AndroidManifest.xml | grep -i notification
```

### Add Debug Logging to main.ts:

```typescript
// Add at the start of your functions
export async function sendLocalNotification() {
  console.log("🔔 Attempting to send local notification...");
  const granted = await ensurePermission();
  console.log("✅ Permission granted:", granted);
  
  try {
    await sendNotification({
      title: "Tauri Notification",
      body: "Local notification is working 🎉",
      channelId: "general",
      autoCancel: true
    });
    console.log("✅ Notification sent successfully");
  } catch (error) {
    console.error("❌ Notification error:", error);
  }
}
```

---

## ⚠️ Known iOS Behavior

**Foreground Notifications:**
iOS does NOT show notifications when the app is in the foreground by default. This is expected behavior. Your `onNotificationReceived` listener will fire, but the notification won't appear in the notification center.

**Solution:** Test with the app backgrounded or locked.

---

## 📦 File Changes Summary

| File | Status | Changes |
|------|--------|---------|
| `tauri-push-test_iOS.entitlements` | ✅ Modified | Added aps-environment entitlement |
| `capabilities/default.json` | ✅ Modified | Changed to mobile schema + added permissions |
| `src/main.ts` | ✅ Modified | Added channelId to notifications |
| `gen/android/*` | ✅ Generated | Android project structure created |

---

## 🚀 Ready to Test

All critical fixes have been applied. Your next steps:

1. **Place google-services.json** in `src-tauri/gen/android/app/` (if using Firebase for Android)
2. **Clean rebuild** both iOS and Android projects
3. **Test incrementally**: Local → Scheduled → Push
4. **Check device logs** if notifications still don't appear

The main issues preventing notifications from working have been resolved:
- ✅ iOS entitlements were empty
- ✅ Android channelId was missing
- ✅ Capabilities used desktop schema
- ✅ Android project wasn't initialized

Good luck! 🎉
