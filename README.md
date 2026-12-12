# HubDeck

HubDeck is a Windows desktop and Android companion project for managing supported personal devices through documented Windows and Android APIs. The current `phase-1` branch contains the Windows foundation: a testable Rust device model, paired Classic/BLE enumeration, current connection state, connected-only battery readings, live Windows Bluetooth device/radio watchers, and SQLite persistence for device metadata and selection. Pairing, networking, notifications, and transfer remain out of scope for these milestones.

## Technology

- Desktop: Tauri 2, React, TypeScript, Vite, Vitest, Rust
- Windows Bluetooth validation: Windows Runtime APIs through the `windows` crate
- Future server and storage dependencies configured: Tokio, Axum, rustls, axum-server, rcgen, rusqlite with bundled SQLite, serde, serde_json
- Android companion: Kotlin, Jetpack Compose, Gradle Wrapper

## Repository structure

```text
HubDeck/
├── desktop/                 # Tauri + React + Rust desktop app
├── android/                 # Native Kotlin + Compose companion
└── docs/
    ├── planning_HubDeck.md  # Full product plan
    └── setup-verification.md
```

See [the product plan](docs/planning_HubDeck.md) for product vision, architecture, security requirements, and development phases.

## Prerequisites

- Windows 11
- Node.js 22.12 or later and npm
- Rust stable with the MSVC toolchain, Visual Studio C++ workload, Windows SDK, and WebView2 Runtime
- Android Studio and Android SDK; current project uses SDK 36 (already installed) and requires Android Studio bundled JDK 25 for Gradle

## Desktop development

From the repository root:

```powershell
Set-Location 'D:\Personal Hobby Projects\HubDeck\desktop'
npm.cmd install
npm.cmd run tauri info
npm.cmd run tauri dev
```

The initial window is **Dashboard**. It shows only devices that are both selected and currently connected, grouped by category. If there are no dashboard devices, use its **Manage Devices** link to select connected devices. Manage Devices lists only devices currently connected to Windows. Newly discovered registry entries receive a **New** label for the current app session. Battery percentage appears only for a connected device when Windows or an uncached BLE Battery Service read returns a valid value; otherwise it says **Battery unavailable**. Use **Refresh devices** for a manual refresh; Bluetooth connection and radio changes also trigger a fresh read. The current Windows interface uses dark mode only.

## Desktop tests and build

```powershell
Set-Location 'D:\Personal Hobby Projects\HubDeck\desktop'
npm.cmd test
npm.cmd run build
```

Rust validation:

```powershell
Set-Location 'D:\Personal Hobby Projects\HubDeck\desktop\src-tauri'
cargo check
cargo test
cargo clippy
cargo fmt -- --check
cargo tree
```

## Android setup and build

`android/local.properties` is machine-specific and ignored by Git. It points to the installed SDK at `C:\Users\madha\AppData\Local\Android\Sdk`. In a PowerShell session, select Android Studio's bundled JDK without changing permanent Java settings:

```powershell
$env:JAVA_HOME = 'D:\AndroidStudio\jbr'
$env:GRADLE_USER_HOME = 'D:\Personal Hobby Projects\HubDeck\work\gradle-home'
Set-Location 'D:\Personal Hobby Projects\HubDeck\android'
.\gradlew.bat --version
.\gradlew.bat assembleDebug
.\gradlew.bat testDebugUnitTest
```

The app uses package `com.hubdeck.companion`, minimum SDK 29, and compile/target SDK 36. The screen displays “HubDeck Companion” and “Development Environment Ready”.

## Physical Android device testing

1. On the phone, open **Settings → About phone** and tap **Build number** seven times (menu names vary by manufacturer).
2. Enable **Developer options → USB debugging**.
3. Connect the phone with a USB data cable and approve its debugging prompt.
4. From PowerShell, run `& "$env:ANDROID_HOME\platform-tools\adb.exe" devices -l`.
5. After confirming the intended device is listed as `device`, install and launch the debug APK:

```powershell
$adb = "$env:ANDROID_HOME\platform-tools\adb.exe"
& $adb install -r 'D:\Personal Hobby Projects\HubDeck\android\app\build\outputs\apk\debug\app-debug.apk'
& $adb shell monkey -p com.hubdeck.companion 1
& $adb shell dumpsys activity activities | Select-String 'com.hubdeck.companion'
```

## Troubleshooting

- **Node/npm script policy:** use `npm.cmd` in PowerShell.
- **Rust linker errors:** verify the Visual Studio Community C++ workload and MSVC target are installed.
- **Android Java selection:** set `$env:JAVA_HOME = 'D:\AndroidStudio\jbr'` only in the build terminal.
- **No Bluetooth devices:** the screen shows only devices confirmed connected in the current read. Paired-only entries are hidden. HubDeck does not pair, connect, or scan for nearby devices. If the device-specific Windows object is unavailable, the current AEP `IsConnected` reading is used; old PnP and battery values never establish connection state.
- **Android build status:** see [setup-verification.md](docs/setup-verification.md) for the observed build result and any remaining environment limitation.

## Current status

The scaffold was committed to `main` as `4e0aed4`; Phase 1 milestones 1, 1b, 2, 3, 4, and 5 are on branch `phase-1`. Dashboard filters selected connected devices and groups them by category. Manage Devices saves selections and shows connected devices only. See [setup verification](docs/setup-verification.md) for environment and milestone notes.
