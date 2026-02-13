# iOS Build Errors - Solutions

## ❌ Errors You're Seeing

1. **Bundle Identifier Error:**
   ```
   The app identifier "com.example.notificationtest" cannot be registered to your development team
   because it is not available.
   ```

2. **Provisioning Profile Errors:**
   ```
   Provisioning profile "iOS Team Provisioning Profile: *" doesn't support the Push Notifications capability.
   Provisioning profile "iOS Team Provisioning Profile: *" doesn't include the aps-environment entitlement.
   ```

---

## 🔧 Solutions

### Solution 1: Change Bundle Identifier (REQUIRED)

The bundle identifier `com.example.notificationtest` is either:
- Already taken by another developer
- Reserved by Apple
- Not allowed with your development team

**Fix:** Change to a unique bundle identifier using your team identifier.

**Update [`src-tauri/tauri.conf.json`](src-tauri/tauri.conf.json:5):**

```json
{
  "identifier": "com.yourname.notificationtest"
}
```

**Replace `yourname` with:**
- Your Apple Developer Team ID (e.g., `com.TEAMID.notificationtest`)
- Your domain (e.g., `com.yourdomain.notificationtest`)
- A unique identifier (e.g., `com.abdulmananzahid.notificationtest`)

**After changing:**
```bash
# Clean and regenerate iOS project
rm -rf src-tauri/gen/apple
cd src-tauri
bun run tauri ios init
```

---

### Solution 2: Create Explicit App ID with Push Notifications

The wildcard provisioning profile (`iOS Team Provisioning Profile: *`) **does NOT support** push notifications.

**You MUST create an explicit App ID in Apple Developer Portal:**

#### Steps in Apple Developer Portal:

1. **Go to:** https://developer.apple.com/account/resources/identifiers/list
2. **Click:** + (Add new identifier)
3. **Select:** App IDs → Continue
4. **Type:** App
5. **Description:** Tauri Push Test
6. **Bundle ID:** Explicit → Enter your new bundle identifier (e.g., `com.abdulmananzahid.notificationtest`)
7. **Capabilities:** Check ✅ **Push Notifications**
8. **Click:** Continue → Register

---

### Solution 3: Create Provisioning Profile with Push Support

After creating the App ID:

1. **Go to:** https://developer.apple.com/account/resources/profiles/list
2. **Click:** + (Add new profile)
3. **Select:** iOS App Development
4. **App ID:** Select the App ID you just created
5. **Certificates:** Select your development certificate
6. **Devices:** Select your test device(s)
7. **Profile Name:** `Tauri Push Test Dev`
8. **Click:** Generate → Download

#### Install the profile:

```bash
# Download the .mobileprovision file, then:
open ~/Downloads/Tauri_Push_Test_Dev.mobileprovision
# This installs it to Xcode
```

---

### Solution 4: Configure in Xcode

After creating the App ID and profile:

1. **Open Xcode project:**
   ```bash
   open src-tauri/gen/apple/tauri-push-test.xcodeproj
   ```

2. **Select target:** `tauri-push-test_iOS`

3. **Signing & Capabilities tab:**
   - ✅ **Automatically manage signing** (if using Xcode automatic signing)
   - OR
   - ❌ Uncheck automatic signing and manually select your provisioning profile

4. **Team:** Select your Apple Developer Team

5. **Bundle Identifier:** Should match your new identifier

6. **Capabilities:**
   - Verify ✅ **Push Notifications** is enabled
   - Verify ✅ **Background Modes → Remote notifications** is enabled

7. **Clean Build Folder:** Product → Clean Build Folder (⇧⌘K)

8. **Build:** Product → Build (⌘B)

---

## 🎯 Quick Fix Workflow

### Option A: Use Your Own Bundle Identifier (Recommended)

```bash
# 1. Update bundle identifier in tauri.conf.json
# Change "com.example.notificationtest" to "com.YOURNAME.notificationtest"

# 2. Clean and regenerate
rm -rf src-tauri/gen/apple
cd src-tauri
bun run tauri ios init

# 3. Open in Xcode
open gen/apple/tauri-push-test.xcodeproj

# 4. In Xcode:
#    - Select tauri-push-test_iOS target
#    - Signing & Capabilities tab
#    - Select your Team
#    - Xcode will automatically create App ID and provisioning profile
#    - Verify Push Notifications capability is enabled

# 5. Build
bun run tauri ios build
```

---

### Option B: Disable Automatic Signing (For Manual Control)

If you want full control over provisioning:

1. **Create App ID with Push capability** (as described above)
2. **Create Provisioning Profile** with that App ID
3. **In Xcode:**
   - Uncheck "Automatically manage signing"
   - Select your provisioning profile manually
   - Build

---

## ⚠️ Important Notes

### For Development Testing:
- Use **Development** provisioning profile
- Entitlements: `<string>development</string>` ✅ (Already set)
- APNs certificate: Development APNs certificate

### For Production/TestFlight:
- Use **Distribution** provisioning profile (App Store or Ad Hoc)
- Entitlements: Change to `<string>production</string>`
- APNs certificate: Production APNs certificate

---

## 🔍 Verify After Fixing

```bash
# Build the app
cd src-tauri
bun run tauri ios build

# Verify entitlements are embedded
cd gen/apple/build/tauri-push-test_iOS.xcarchive/Products/Applications/
codesign -d --entitlements :- tauri-push-test.app

# Should show:
# <key>aps-environment</key>
# <string>development</string>
```

---

## 📝 Summary

The notification configuration you already applied is **CORRECT**. The build errors are **NOT** related to notification code, but to Apple's code signing requirements:

1. ✅ Entitlements file is correct (`aps-environment` added)
2. ✅ Notification code is correct (channelId added)
3. ❌ Bundle identifier needs to be changed
4. ❌ Explicit App ID with Push capability needed
5. ❌ Provisioning profile with push support needed

**Next action:** Change the bundle identifier in [`tauri.conf.json`](src-tauri/tauri.conf.json:5) to something unique under your Apple Developer account.
