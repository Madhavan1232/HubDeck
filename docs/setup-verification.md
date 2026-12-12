# HubDeck setup verification

**Setup date:** December 12, 2026  
**Project directory:** `D:\Personal Hobby Projects\HubDeck`  
**Scope:** This document records initial environment setup and subsequent Phase 1 verification notes. Pairing, server, Android integration, notifications, and file-transfer features remain outside the current Windows foundation.

## Planning document

The supplied `planning_HubDeck.md` was copied to this directory from `C:\Users\madha\Downloads\planning_HubDeck.md`. SHA-256 hashes matched after copying, confirming that the contents were preserved.

## Environment audit

| Component | Observed version/configuration | Status |
|---|---|---|
| Windows | Windows 11, build 10.0.26300 x64 | PASS |
| Node.js | 22.20.0 | PASS |
| npm | 10.9.3 | PASS |
| Rust | rustc 1.100.1, stable MSVC target | PASS |
| Cargo | 1.100.1 | PASS |
| Rust components | rustfmt and clippy installed | PASS |
| Visual Studio | Community 2022; Native Desktop C++ workload detected | PASS |
| WebView2 | 158.0.4370.61 | PASS |
| Android Studio | Installed at `D:\AndroidStudio` (pre-existing) | PASS |
| Android bundled JDK | OpenJDK 25.0.4.1 | PASS |
| Android SDK | `C:\Users\madha\AppData\Local\Android\Sdk` | PASS |
| Installed SDK platforms | 34, 36, 37.0 | PASS |
| Installed Build Tools | 34.0.0, 35.0.0, 36.0.0 | PASS |
| Android CLI | 1.1.17205650 | PASS |
| ADB device list | No devices attached | BLOCKED |

## Selected project versions

| Component | Selected version/configuration |
|---|---|
| Tauri | 2.13.0 (CLI and Rust crate) |
| React | 19.1.0 |
| TypeScript | 6.0.3 |
| Vite | 8.4.2 |
| Vitest | 5.1.2 (Node engine requires `^22.12.0`; installed Node is 22.20.0) |
| Rust Windows bindings | `windows` 0.62.2 and `windows-future` 0.3.2 |
| Tokio | 1.54.2 (`rt-multi-thread`, `macros`, `sync`, `time`, `net`, `io-util`) |
| Axum | 0.8.9 (`ws` enabled) |
| axum-server | 0.9.2 (`tls-rustls-ring`) |
| rustls | 0.23.49 (`ring`, `std`, `tls12`; default crypto provider disabled) |
| rcgen | 0.14.12 (`ring`, `pem`) |
| rusqlite | 0.44.0 (`default-features = false`, `bundled`) |
| serde / serde_json | 1.0.230 / 1.0.157 (serde derive enabled) |
| Android Gradle Plugin | 9.0.1 |
| Gradle Wrapper | 9.1.0; verified running on bundled Java 25.0.4.1 |
| Android Kotlin plugin | Compose template version 2.3.20 |
| Android SDK levels | compile 36, target 36, minimum 29 |
| Android package | `com.hubdeck.companion` |

The Android CLI's supported `empty-activity` Compose template defaulted to API 37 with an older AGP. API 36 was selected because it is already installed and compatible with the generated AGP 9.0.1 configuration. The app remains set to min SDK 29.

## Commands and results

| Check | Result | Observed details |
|---|---|---|
| `npm.cmd install` in `desktop` | PASS | 0 reported vulnerabilities |
| `npm.cmd run tauri info` | PASS | Detected Windows, WebView2, MSVC, Rust, React/Vite, Tauri 2.13.0 |
| `npm.cmd test` | PASS | 1 test file, 2 tests passed |
| `npm.cmd run build` | PASS | TypeScript check and Vite production build completed |
| `cargo check` in `desktop/src-tauri` | PASS | Windows API command and dependency graph compiled |
| `cargo tree --depth 1` | PASS | Required direct crates present and locked |
| `cargo test` | PASS | 0 Rust tests; no failures |
| `cargo clippy` | PASS | Completed; Cargo warns that future server/storage dependencies are currently unused |
| `cargo fmt -- --check` | PASS | Completed after formatting |
| `npm.cmd run tauri dev` | PASS | Vite bound to localhost on port 1420; desktop process and window opened |
| Rust-to-React command invocation | PASS | UI loaded paired devices from the Rust command; refresh repeated successfully |
| Paired Bluetooth enumeration | PASS | Four paired Classic device names displayed; no paired BLE entries returned; no API error |
| `.\gradlew.bat --version` | PASS | Gradle 9.1.0 launched with JDK 25.0.4.1 |
| `.\gradlew.bat assembleDebug` | BLOCKED | Gradle 9.1.0 failed during settings validation with `Configuring project ':' without an existing directory is not allowed`. The project path exists and PowerShell can write to it, but the Java file-system permission checks reported directories as non-writable in this execution environment. The build task did not start. |
| `.\gradlew.bat testDebugUnitTest` | NOT RUN | Not run because Android Gradle configuration failed before tasks could be scheduled. |
| Android debug APK existence | BLOCKED | No APK produced because `assembleDebug` did not start. |
| `adb devices -l` | PASS (empty result) | ADB server started and reported no connected devices. |
| Physical Android install/launch | BLOCKED | No APK and no authorized phone connected. |

No claims are made about successful Android compilation, APK generation, installation, or phone launch.

## Bluetooth smoke-test notes

The temporary Tauri command uses Windows Runtime paired-state selectors for Bluetooth Classic and BLE, runs enumeration on a blocking worker, initializes a WinRT MTA apartment there, reports errors to the UI, and deduplicates entries by device ID. The UI labels records **Paired** and explains that paired state is not proof of an active connection. It does not pair, connect, or scan nearby devices.

The actual Windows result was four paired Bluetooth Classic entries and zero returned BLE entries. This verifies API invocation and real Classic names on this PC. It does not verify retrieval of a paired BLE device name, because none was returned during the run.

## Errors, causes, and fixes

- The handover's initial planning-document path was not present in the project. The supplied Downloads copy was later provided and copied byte-for-byte into `docs/`.
- Android CLI template discovery first attempted to write under the installed SDK. A project-local temporary SDK metadata directory was selected with Android CLI's documented `--sdk` option; no existing SDK package was changed or installed.
- The Android template attempted API 37 with AGP 9.0.1. The project was configured to use installed API 36 and keep min SDK 29.
- Gradle's default local build-cache directory was rejected as unwritable; optional build caching was disabled. Gradle then continued to reject the project directory during its own settings validation. The path exists and can be written by PowerShell, but Java `File.canWrite()` / `Files.isWritable()` reported false for the checked paths. No workaround that weakens workspace isolation was applied.
- Rust initially had an import of a private helper trait; the unnecessary import was removed because `.join()` is inherent on the Windows async operation type.
- Rust formatting check found formatting differences; `cargo fmt` was run, and the final format check passed.

## Files created or changed

- `.gitignore`, `README.md`
- `docs/planning_HubDeck.md`, `docs/setup-verification.md`
- `desktop/` Tauri/React/TypeScript scaffold, npm lockfile, Vitest config/test, temporary Bluetooth command and UI, Cargo dependencies/lockfile
- `android/` Kotlin/Compose scaffold, Gradle wrapper, API/package settings, minimal ready screen, local ignored SDK path

Generated build artifacts, dependency folders, and temporary CLI/Cargo/Gradle caches are ignored under `work/`, `target/`, `node_modules/`, and Gradle build paths. No nested Git repositories or remotes were created. No permanent `JAVA_HOME`, system SDK package, firewall, Bluetooth, or phone settings were changed.

## Remaining actions

1. Resolve the environment's Java write-check failure for Gradle project configuration, then rerun `assembleDebug` and `testDebugUnitTest`.
2. Connect the physical Android phone, enable Developer Options and USB debugging, approve the computer's ADB key prompt, then install and launch the APK.
3. If BLE retrieval is to be confirmed, pair a BLE device in Windows Settings and rerun the smoke test.

## Next recommended development phase

Continue Phase 0 technical validation from the product plan after Android build/device verification. Keep the next spike bounded to confirming BLE paired-state behavior and supported Windows device connection-state APIs. Do not start production dashboard, server, database schema, pairing, notification, or transfer features until separately authorized.

## Official compatibility references

- [Tauri 2 project creation](https://v2.tauri.app/start/create-project/)
- [Windows device enumeration APIs](https://learn.microsoft.com/en-us/windows/apps/develop/devices-sensors/enumerate-devices)
- [Gradle Java compatibility matrix](https://docs.gradle.org/current/userguide/compatibility.html)
- [Android Gradle Plugin and API compatibility](https://developer.android.com/build/releases/about-agp)
- [AGP 9.0.1 release reference](https://developer.android.com/build/releases/past-releases/agp-9-0-0-release-notes)


## Phase 1 progress note

On branch `phase-1`, the temporary paired-device verification command was replaced by a testable device model and Bluetooth platform trait. Each refresh reads `System.Devices.Aep.IsConnected` and attempts the transport-specific Bluetooth connection API. A current AEP true value is used when Windows does not materialize a Classic/BLE device object; a transport Connected value requires AEP true, while AEP false prevents an endpoint from remaining Connected. PnP nodes and battery values do not establish connection state. The UI shows connected devices only and hides local API diagnostics. DeviceWatcher and radio state events trigger fresh reads as milestone 2 work. The Windows Settings comparison of the Nord Buds battery remains pending because Bluetooth was off during that inspection.

## Phase 1 milestone 2 watcher implementation

The Windows platform trait now starts paired Classic and BLE `DeviceWatcher`s and subscribes to Added, Updated, and Removed events, plus `Radio.StateChanged`. The Tauri app debounces these notifications and performs a fresh radio/device read. Automated Rust and frontend checks passed during implementation, and live connection/radio updates were manually verified in the desktop app.

## Phase 1b battery note

Battery readings are included only when the endpoint is connected. BLE uses an uncached GATT read of Battery Service `0x180F` / Battery Level `0x2A19`; Classic reads the undocumented Windows PnP property `{104EA319-6EE2-4701-BD47-8DDBF425BBE5}`, property 2, from present related nodes matched by Bluetooth address. The property access is isolated in the Windows Bluetooth platform implementation. Missing or invalid readings are reported as unavailable.

Windows Settings was inspected for the requested OnePlus Nord Buds 2r comparison, but Bluetooth was turned off at that time, so Settings did not expose a battery percentage and no numeric comparison could be made.

## Phase 1 milestone 3 SQLite registry

Added a versioned SQLite migration for device identity and metadata plus `is_selected`. Each refresh upserts observed paired-device records and reapplies saved selection. Disconnected devices remain in the registry so selection survives reconnects. Current connection state and battery readings are deliberately not stored. Rust unit tests cover migration idempotency, selection persistence across reopen and refresh, deselection, and exclusion of live fields. `cargo fmt --check`, `cargo test` (18 passed), `cargo clippy --all-targets -- -D warnings`, and `npm test -- --run` (2 passed) passed during this milestone.

## Phase 1 milestone 4 Manage Devices

The connected-only Manage Devices screen now provides a checkbox for each current device, persists selection through the SQLite command, and labels devices first discovered in the registry as **New** for the remainder of the current app session. The UI retains newly discovered IDs across refreshes so a paired device that connects later in the same session can still be marked **New**. Manual verification of selecting a device, restarting HubDeck, and confirming the checkbox remains selected is pending.

## Phase 1 milestone 5 Dashboard

The default Dashboard view filters to devices that are both selected and currently connected, then groups them by category. Its empty state links to Manage Devices. The desktop remains dark mode only per the user's preference. Manual verification of category grouping and selected/connected filtering is pending.
