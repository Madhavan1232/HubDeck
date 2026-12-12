# HubDeck --- Full Project Planning

**Project title:** HubDeck\
**Document:** `planning_HubDeck.md`\
**Product type:** Windows-centered universal wireless device management
and personal-device integration platform\
**Primary platforms:** Windows desktop and Android companion app\
**Connectivity:** Wi-Fi and Bluetooth\
**iOS:** Out of scope

------------------------------------------------------------------------

## 1. Product vision

HubDeck is a Windows application that acts as a central hub for
discovering, monitoring, and interacting with supported devices that are
currently connected to the Windows PC through Wi-Fi or Bluetooth.

HubDeck is intended to bring multiple device categories into one
interface:

-   Android smartphones and tablets
-   Smartwatches and other wearables, where their protocols expose
    useful information
-   Bluetooth earbuds, headphones, and speakers
-   Keyboards, mice, game controllers, and other peripherals
-   Compatible Wi-Fi devices that expose discoverable services or an
    integration API

HubDeck also includes an Android companion application to provide
phone-specific features such as live notifications, approved file
access, screen sharing, and supported remote actions.

**Product principle:** Discover what is actually connected, identify
what each device can do, and expose only the actions supported by its
hardware, protocols, operating system, and granted permissions.

HubDeck must not promise unrestricted access to every device. Wi-Fi and
Bluetooth provide communication paths; they do not automatically grant
access to a device's private data or controls.

------------------------------------------------------------------------

## 2. Goals and non-goals

### 2.1 Goals

1.  Show currently connected supported devices in one Windows dashboard.
2.  Distinguish connected, paired, disconnected, and unknown/unverified
    states.
3.  Discover devices through Windows Bluetooth and supported
    local-network integrations.
4.  Identify device categories, available protocols, and capabilities.
5.  Provide a secure Android-to-Windows companion connection.
6.  Synchronize Android notifications live when the user grants
    notification access.
7.  Integrate email through authorized provider APIs.
8.  Support WhatsApp notification previews and available notification
    reply actions, subject to Android and WhatsApp behavior.
9.  Transfer files using explicit Android file/storage permissions.
10. Mirror the Android screen with Android's user-approved
    screen-capture mechanism.
11. Provide peripheral controls where standard profiles or vendor APIs
    support them.
12. Require user approval for sensitive operations and make permissions
    revocable.

### 2.2 Non-goals

-   iOS or macOS support.
-   Discovering every device merely because it is on the same Wi-Fi
    network.
-   Bypassing Android, Windows, WhatsApp, or manufacturer security
    restrictions.
-   Reading private app databases or extracting encrypted WhatsApp
    history.
-   Universal remote control of all smartwatches, earbuds, speakers, or
    peripherals.
-   Replacing device-manufacturer applications where proprietary
    features require them.
-   Cloud-based remote access in the initial release.
-   Universal USB device management. The Windows dashboard only lists
    currently connected external USB devices and hides built-in components,
    hubs, and host controllers.

------------------------------------------------------------------------

## 3. Scope and device support model

HubDeck uses a **capability-based** model. A device is not assumed to
support every feature in its category.

  ------------------------------------------------------------------------
  Device category         Discovery/integration    Potential HubDeck
                          path                     capabilities
  ----------------------- ------------------------ -----------------------
  Android phone           HubDeck Android companion Notifications, approved
                          over authenticated Wi-Fi files, battery/status,
                          session; optional        screen sharing,
                          Bluetooth identity       supported remote
                          association              actions

  Android tablet          Same as Android phone    Notifications, approved
                                                   files, battery/status,
                                                   screen sharing,
                                                   supported remote
                                                   actions

  Smartwatch              Bluetooth connection     Connection state,
                          state, standard GATT     exposed battery/service
                          services, or             data, limited supported
                          manufacturer-supported   controls
                          integration              

  Earbuds/headphones      Windows Bluetooth and    Connection state, audio
                          audio endpoint APIs;     routing, volume/media
                          standard                 controls, battery if
                          profiles/services where  exposed
                          available                

  Speakers                Windows Bluetooth/audio  Connection state, audio
                          endpoint APIs or         routing, volume and
                          supported Wi-Fi          playback controls where
                          service/API              supported

  Keyboard/mouse          Windows device/input     Connection state and
                          enumeration and          limited exposed
                          supported device APIs    properties; not
                                                   arbitrary device
                                                   internals

  Game controller         Windows                  Connection state and
                          game-controller/input    supported input/device
                          APIs                     properties

  Other Wi-Fi device      Authenticated            Only the actions
                          integration, mDNS/SSDP   exposed by that
                          service discovery, or    service/API
                          documented device API    

  External USB device     Current Windows USB       Current connection
                          device/container state;   state and Windows
                          exclude local-machine     reported category;
                          components, hubs, and      no arbitrary device
                          host controllers           control
  ------------------------------------------------------------------------

### 3.1 Connection-state definitions

-   **Connected:** For Bluetooth, the current refresh reads
    `System.Devices.Aep.IsConnected=true` from the current Windows device
    information result. When a corresponding
    `BluetoothDevice.ConnectionStatus` or
    `BluetoothLEDevice.ConnectionStatus` is available, it must not report
    Disconnected; a Connected transport result also requires AEP true.
    Pairing, a present PnP node, and cached battery data are never
    connection evidence. A failed or conflicting current read does not
    preserve a previous Connected state.
-   **Paired:** A Bluetooth trust/pairing relationship exists, but an
    active connection is not confirmed.
-   **Disconnected:** A previously known device is not currently
    connected.
-   **Unknown:** Windows or the device protocol does not expose enough
    information to verify the current state.
-   **Available capability:** The relevant device/API has explicitly
    reported or passed a capability check.
-   **Unavailable capability:** The capability is unsupported, not
    exposed, or permission has not been granted.

The single dashboard shows only devices confirmed connected in the current
refresh. Bluetooth pairing and historical registry records are never
connection evidence. USB entries require a current connected reading for an
external device container; built-in components, hubs, and host controllers
are hidden. A Wi-Fi network connection alone does not create a device entry;
the Wi-Fi tab remains empty until an authenticated companion session exists.
Battery is shown only for a currently connected Bluetooth device with a
valid 0–100 reading. On manual refresh, HubDeck checks Bluetooth radio state
and reports its off, no-adapter, unavailable, or no-connected-devices state.

### 3.2 Discovery boundary

Bluetooth discovery should not run as an open-ended nearby-device
scanner for the default dashboard. HubDeck should enumerate
paired/connected devices and monitor connection changes using supported
Windows APIs. BLE connection and GATT state must be treated separately
from advertisements: seeing an advertisement does not mean a device is
connected.

For Wi-Fi, HubDeck cannot reliably enumerate all clients connected to a
router. The initial supported Wi-Fi device list should consist of: -
Android devices with an authenticated HubDeck companion session. -
Devices exposing an active, supported service or documented
integration. - Devices with which HubDeck has an established session.

mDNS/SSDP may help discover services, but service discovery alone is not
proof of an active HubDeck session or permission to control the device.

------------------------------------------------------------------------

## 4. User roles and primary workflows

### 4.1 Primary user

A Windows PC owner who wants to manage their own connected devices and
personal information from one desktop application.

### 4.2 First-run workflow

1.  Install HubDeck on Windows.
2.  Open HubDeck and review the privacy/security explanation.
3.  The desktop enumerates supported connected Bluetooth devices.
4.  The user installs HubDeck Companion on their Android phone/tablet.
5.  The user pairs the Android app with Windows by scanning a QR code
    that carries the PC's certificate fingerprint (section 8.1).
6.  Both sides verify the pairing and establish an encrypted local
    session.
7.  HubDeck displays the Android device as connected.
8.  The user enables individual Android permissions/features when
    needed.
9.  HubDeck reports exactly which features are available and why
    unavailable features cannot be used.

### 4.3 Returning workflow

1.  HubDeck starts or is opened on Windows.
2.  Windows connection watchers refresh connected Bluetooth devices.
3.  The Android companion reconnects to the trusted PC when both are
    available on the local network and the Android OS allows background
    execution.
4.  HubDeck restores the session and synchronizes permitted state/events.
5.  The dashboard updates device status and capability availability.

Do not promise uninterrupted Android background connectivity: Android
battery optimization, background execution rules, network changes, and
force-stop behavior can interrupt the companion. Show stale/disconnected
status rather than pretending the device is live.

------------------------------------------------------------------------

## 5. Functional requirements

### 5.1 Universal device dashboard

-   Open directly to one dashboard with Bluetooth, Wi-Fi, and USB tabs.
-   Show all currently connected devices automatically; never show paired,
    disconnected, or previously connected devices.
-   Group current tab devices in boxes ordered Audio, Input, Phones,
    Wearables, Controllers, Storage, and Other. Hide an empty group entirely.
-   Use Windows-reported category/class metadata rather than device names;
    unknown classifications go in Other.
-   Each device card shows its name, category, Connected badge, and battery
    only when a valid current Bluetooth battery reading is available.
-   Bluetooth off shows **Bluetooth is turned off**, instructions to enable
    it, and an **Open Bluetooth Settings** button. Bluetooth on with no
    connected devices shows **No Bluetooth devices connected**.
-   USB lists current external devices only, including Windows Portable Devices
    (MTP) phones exposed over USB, and hides hubs, host controllers, and
    built-in laptop components. Its empty state is **No USB devices
    connected**.
-   Wi-Fi network membership alone is not device connectivity. Until the
    authenticated phone companion exists, show **No Wi-Fi devices connected**.
-   Update automatically on device connect/disconnect/removal and retain a
    manual Refresh action as a backup.
-   Persist only non-live device metadata as needed. Always refresh
    connection state and battery readings from Windows.

### 5.2 Bluetooth management

-   Enumerate supported Bluetooth devices through Windows APIs.
-   Monitor device arrival/removal and connection/property changes.
-   Use Windows `DeviceWatcher` Added, Updated, and Removed events for
    paired Classic and BLE endpoints, and `Radio.StateChanged` for
    Bluetooth adapter on/off changes. Event handlers trigger a fresh
    enumeration and radio read; they do not treat the event itself as a
    connected-state value.
-   Distinguish Bluetooth Classic from Bluetooth Low Energy.
-   Use GATT only for services/characteristics actually exposed by the
    device.
-   Use standard profiles where applicable.
-   Show pairing separately from active connection.
-   Do not attempt to connect or control devices through
    undocumented/proprietary commands.
-   Provide Windows settings navigation when a pairing or system-level
    action cannot safely be performed in-app.

### 5.3 Wi-Fi management

-   Run the local server on the Windows PC. HubDeck Android agents connect
    to it as clients; the PC never opens connections to the phone.
-   Maintain authenticated local sessions with HubDeck Android agents.
-   Discover documented local services using mDNS/SSDP where
    appropriate.
-   Validate service identity before enabling controls.
-   Use HTTPS and secure WebSocket (WSS) only.
-   Avoid router scanning or network-wide probing as a substitute for
    actual device integration.
-   Support reconnect and session-expiry handling.

### 5.4 Android companion

The Android app is the trusted bridge for phone-specific features.

Responsibilities: - Pairing and device identity. - Secure session
establishment. - Permission education and permission-state reporting. -
Notification event forwarding. - File selection and transfer. -
Battery/device information where Android exposes it. - Screen capture
session initiation. - Supported remote actions. - Connection health and
foreground-service notifications when required. - User-visible controls
to pause, disconnect, revoke, or remove the Windows PC.

### 5.5 Notifications

-   Use Android `NotificationListenerService` after the user explicitly
    enables Notification Access in Android settings.
-   Forward permitted notification metadata and content to the paired
    Windows PC.
-   Respect notification redaction, work-profile policies, app privacy
    settings, and content visibility.
-   Allow per-app inclusion/exclusion.
-   Support notification dismissal or reply only when the notification
    exposes the corresponding action and Android permits it.
-   Do not claim access to an application's complete message history.
-   Provide pause and revoke controls.

### 5.6 Email

Email should be a separate provider integration rather than depending
solely on Android notification previews.

Initial provider: - Gmail API with OAuth 2.0.

Potential later providers: - Microsoft Graph for Outlook/Microsoft
365. - IMAP/SMTP only where the provider supports it and the user
explicitly configures it securely.

Features: - Account connection and disconnection. - Inbox
synchronization. - Read/search messages. - Compose and reply. -
Attachment listing and download/upload where supported. - Mark
read/unread, archive, and label/folder actions where supported. - Sync
cursor/history tracking and push notifications where available. -
Encrypted token storage and revocation.

Email content is sensitive. Do not copy full message bodies into logs.
Store only the minimum cache needed, with a user-configurable retention
policy.

### 5.7 WhatsApp

Initial supported scope: - Forward WhatsApp notifications that Android
exposes to the notification listener. - Show sender/app metadata and
preview text only when the notification makes it available. - Offer
reply only when a valid Android notification action is present. -
Provide an action to open WhatsApp or its supported linked-device
experience.

Explicit limitations: - Do not extract WhatsApp private databases. - Do
not bypass end-to-end encryption. - Do not use unofficial WhatsApp Web
automation or undocumented private APIs as a core dependency. - Do not
promise full personal chat history, arbitrary conversation search, or
reliable media access through notification APIs. - The WhatsApp Business
Platform is not a general API for reading a user's personal WhatsApp
inbox.

### 5.8 File manager

-   Use Android Storage Access Framework for user-selected files and
    folders.
-   Use MediaStore for eligible shared media access.
-   Transfer files over the authenticated encrypted local session.
-   Show transfer progress, pause/cancel where feasible, and retry
    safely.
-   Validate filenames and file sizes.
-   Avoid unrestricted storage claims; Android scoped storage applies.
-   Do not access app-private directories belonging to other
    applications.

### 5.9 Screen mirroring and remote access

-   Use Android MediaProjection for user-approved screen capture.
-   Explain capture purpose before requesting consent.
-   Show a persistent, visible active-session state where required by
    Android.
-   Allow the user to stop sharing immediately.
-   Stream frames over the authenticated local connection.
-   Adapt resolution/frame rate to network and device performance.
-   Do not capture protected/secure content that Android prevents from
    being captured.
-   Treat remote input as a separate capability.

Remote input options: - ADB-based control for development/advanced
user-configured environments, with explicit setup and security
warnings. - Accessibility-based interaction only where the use case
qualifies under Android policies, with clear disclosure and explicit
user enablement. - Do not claim that a normal third-party Android app
can inject arbitrary touch events into every app without special
privileges. - Provide keyboard/mouse interaction only where the selected
mechanism and Android version support it.

### 5.10 Audio and peripherals

-   Use Windows audio endpoint APIs for audio devices.
-   Use Windows Bluetooth APIs for supported connection information.
-   Support system volume and output selection where Windows APIs
    permit.
-   Use standard media-session controls when available.
-   Read battery only when the Bluetooth device, driver, or Windows API
    exposes it.
-   Do not promise access to proprietary ANC, equalizer, touch gestures,
    or firmware settings without a vendor API.
-   For keyboards/mice, focus on connection status and Windows-exposed
    properties; avoid intercepting input unnecessarily.

------------------------------------------------------------------------

## 6. Architecture

### 6.1 High-level architecture

``` text
                         HUBDECK
                 Windows Desktop Application
             React + TypeScript + Tauri shell
                              |
                    UI / Command API
                              |
                    Application Core
             +----------------+----------------+
             |                |                |
       Device Registry   Event Manager   Capability Manager
             |                |                |
       +-----+------+         |         +------+------+
       |            |         |         |             |
 Bluetooth      Wi-Fi     Secure      Device       Permission
 Engine         Session   Event Bus   Profiles      Policy
       |            |         |         |             |
       +------------+---------+---------+-------------+
                              |
                   Windows Native Layer (Rust)
                  `windows` crate + LAN server
                              |
        +---------------------+----------------------+
        |                     |                      |
 Bluetooth devices     Windows audio/input     Android sessions
        |                                            |
        |                                    HubDeck Companion
        |                                    Kotlin / Android
        |                                            |
        |                       +--------------------+------------------+
        |                       |          |          |         |       |
        |                  Notifications  Files    Screen    Device  Approved
        |                                          capture   status   actions
        |
        +------------------ Supported Wi-Fi integrations

                         Local SQLite
             Device registry, settings, sync cursors,
                 session metadata, limited cache
```

### 6.2 Architectural principles

-   Modular monolith for the first release; avoid premature
    microservices.
-   Native Windows integration behind stable interfaces.
-   The Windows PC is the server and the Android companion is the client,
    communicating through a versioned protocol.
-   Capability registry drives the UI; do not hardcode controls by
    brand.
-   Event-driven updates rather than constant polling.
-   Separate transport (Wi-Fi/Bluetooth) from device capability.
-   Separate personal-data integrations (email/notifications) from
    peripheral discovery.
-   Explicit permission checks at the point of action.
-   Every command returns a structured success/failure result.

### 6.3 Suggested technology stack

  Layer                    Technology                              Purpose
  ------------------------ --------------------------------------- -----------------------------------------
  Desktop UI               React + TypeScript                      Dashboard and device views
  Desktop shell            Tauri                                   Windows desktop packaging
  Windows native layer     Rust + `windows` crate                  Device, audio and Bluetooth APIs
  PC server                Rust (`axum` + `rustls`)                HTTPS and WebSocket server for Android
  Certificate generation   `rcgen`                                 Self-signed certificate for the PC
  Android app              Kotlin + Jetpack Compose                Companion agent (client)
  Local communication      HTTPS + secure WebSocket (WSS)          Encrypted sessions and events
  Device discovery         Windows device APIs, mDNS/SSDP          Connected device/service discovery
  Bluetooth                `Windows.Devices.Bluetooth` via Rust    Classic/BLE integration
  BLE data                 GATT                                    Exposed services/characteristics
  Email                    Gmail API + OAuth 2.0                   Authorized email access
  Android notifications    NotificationListenerService             User-approved notification access
  Android files            Storage Access Framework / MediaStore   User-approved file access
  Screen capture           MediaProjection                         User-approved screen sharing
  Database                 SQLite                                  Local structured data
  Secret storage           Windows Credential Manager / Android    Tokens, private keys and encryption keys
                           Keystore
  Testing                  Cargo test, Vitest, Playwright, JUnit,  Unit/integration/UI tests
                           Android instrumentation

The project uses three languages: TypeScript (UI), Rust (desktop core)
and Kotlin (Android). There is no separate C#/.NET helper and no
inter-process layer to maintain. Phase 0 must confirm that the `windows`
crate exposes the Bluetooth, device-watcher and audio APIs HubDeck needs.
Reconsider a C# helper only if a required API proves impractical from Rust.

Keep the Tauri frontend isolated from privileged operations. Expose a
narrow, validated set of Tauri commands from the Rust core instead of
granting the webview broad system access.

------------------------------------------------------------------------

## 7. Core modules and responsibilities

### 7.1 Windows desktop modules

  Module                    Responsibility
  ------------------------- --------------------------------------------------
  Dashboard                 Connected-device overview and summaries
  Device Registry           Canonical device records and state
  Bluetooth Engine          Bluetooth enumeration and state monitoring
  Wi-Fi Session Manager     Authenticated local sessions
  Capability Manager        Available actions per device
  Event Manager             Real-time events and subscriptions
  Android Session Manager   Pairing, authentication, incoming sessions
  LAN Server                HTTPS/WSS listener, certificate, firewall rule
  Notification Center       Android notification feed
  Email Center              Provider-backed inbox and compose
  WhatsApp View             Notification-based message previews/actions
  File Manager              File transfer UI and progress
  Remote Access             Screen-view session and supported controls
  Audio Center              Windows audio endpoint and media controls
  Permission Center         Feature grants, approvals, revocation
  Settings                  Startup, retention, network and privacy settings
  Audit Viewer              Security-relevant action history

### 7.2 Android companion modules

  Module                  Responsibility
  ----------------------- --------------------------------------------
  Pairing                 QR/code pairing and trust establishment
  Session Client          Connects to the PC with certificate pinning
  Permission Manager      Explain and report Android permissions
  Notification Listener   Forward allowed notification events
  File Provider           SAF/MediaStore selection and transfer
  Screen Capture          MediaProjection session
  Device Information      Exposed battery/model/status
  Action Handler          Execute only supported, authorized actions
  Sync Manager            Queue, retry and deduplicate events
  Privacy Controls        Pause, disconnect, revoke PC access

### 7.3 Capability registry

Every device should report a capability document. Example:

``` json
{
  "deviceId": "stable-device-id",
  "category": "android-phone",
  "transport": ["wifi"],
  "connectionState": "connected",
  "capabilities": {
    "notifications": {
      "available": true,
      "permissionGranted": true
    },
    "fileTransfer": {
      "available": true,
      "permissionGranted": true
    },
    "screenCapture": {
      "available": true,
      "permissionGranted": false
    },
    "remoteInput": {
      "available": false,
      "reason": "No supported input mechanism configured"
    }
  }
}
```

The example is illustrative. The app must calculate actual values from
Android permission state, Windows APIs, device services, and active
sessions.

Capability states should include: - `available` -
`permission_required` - `unsupported` - `temporarily_unavailable` -
`not_connected` - `unknown`

------------------------------------------------------------------------

## 8. Communication protocol

### 8.1 Pairing and certificate trust

The PC is the server. A home PC will not normally have a publicly trusted
certificate, so trust is established during pairing.

1.  On first run, Windows generates a key pair and a self-signed
    certificate. The private key is kept in protected storage.
2.  The user starts pairing on the PC, which shows a QR code containing:
    protocol version, PC local addresses and port, the SHA-256 fingerprint
    of the certificate, a single-use pairing token and its expiry time.
3.  Android scans the QR code, connects over TLS and accepts the server
    only if the certificate fingerprint matches. A mismatch aborts pairing.
4.  Android creates its own key pair in the Android Keystore and sends the
    public key with the pairing token.
5.  The PC verifies the token, asks the user to confirm the phone's name,
    and stores the phone's public key.
6.  Android stores the pinned fingerprint. On each later session it checks
    the fingerprint again and proves its identity by signing a fresh
    challenge from the PC.
7.  Revocation, or a changed certificate or device key, requires pairing
    again. A changed IP address does not: find the PC again with mDNS and
    apply the same pin.

Manual code entry, if offered, must also show the certificate fingerprint
on both screens for the user to compare. A short code alone does not
verify the server.

Implementation note: Android's default TLS checks reject a self-signed
certificate. Use a trust manager and hostname verifier scoped to the
HubDeck client that accept only the pinned certificate. Never use a
trust-all implementation.

Use established cryptographic libraries and TLS. Do not design custom
encryption.

### 8.2 WebSocket event envelope

Use a versioned envelope:

``` json
{
  "protocolVersion": 1,
  "eventId": "uuid",
  "deviceId": "stable-device-id",
  "type": "notification.posted",
  "timestamp": "2026-12-12T10:00:00Z",
  "payload": {},
  "requiresAcknowledgement": true
}
```

Example event types: - `device.connected` - `device.disconnected` -
`device.capabilities.updated` - `device.battery.updated` -
`notification.posted` - `notification.removed` -
`file.transfer.progress` - `screen.session.started` -
`screen.session.stopped` - `command.requested` - `command.completed` -
`permission.changed`

### 8.3 Reliability

-   Use event IDs for deduplication.
-   Acknowledge events that must not be lost.
-   Keep a bounded retry queue.
-   Use exponential backoff with jitter.
-   Reconcile current state after reconnect.
-   Mark data stale when the connection is lost.
-   Avoid replaying sensitive commands automatically after a reconnect.
-   Expire commands that are no longer relevant.

### 8.4 Network security

-   Bind the PC server to the intended local interfaces only.
-   Add a Windows Firewall inbound rule for private networks only.
-   Authenticate every session.
-   Encrypt traffic with TLS and pin the PC certificate on Android.
-   Validate device identity and protocol version.
-   Use short-lived, single-use pairing tokens.
-   Prevent replay of sensitive commands.
-   Rate-limit pairing attempts and commands.
-   Do not expose the service to the public internet by default.

------------------------------------------------------------------------

## 9. Data model and database plan

Suggested SQLite tables:

  -----------------------------------------------------------------------
  Table                               Important fields
  ----------------------------------- -----------------------------------
  `devices`                           `id`, `name`, `category`,
                                      `manufacturer`, `model`,
                                      `last_seen_at`

  `device_transports`                 `id`, `device_id`, `transport`,
                                      `address_hash`, `state`

  `device_capabilities`               `id`, `device_id`, `capability`,
                                      `state`, `metadata_json`

  `device_sessions`                   `id`, `device_id`, `started_at`,
                                      `ended_at`, `session_state`

  `trusted_devices`                   `id`, `device_id`, `public_key`,
                                      `trusted_at`, `revoked_at`

  `permission_grants`                 `id`, `device_id`, `permission`,
                                      `granted_at`, `revoked_at`

  `sync_cursors`                      `provider`, `account_id`, `cursor`,
                                      `updated_at`

  `email_accounts`                    `id`, `provider`, `account_label`,
                                      `connected_at`

  `notification_events`               `id`, `device_id`, `source_key`,
                                      `app_package`, `title_encrypted`,
                                      `text_encrypted`,
                                      `posted_at`, `removed_at`,
                                      `retention_expiry`

  `file_transfers`                    `id`, `device_id`, `direction`,
                                      `status`, `bytes_total`,
                                      `bytes_done`

  `audit_events`                      `id`, `action`, `device_id`,
                                      `timestamp`, `result`

  `app_settings`                      `key`, `value_json`, `updated_at`
  -----------------------------------------------------------------------

Database rules: - Do not store OAuth access/refresh tokens as plain
SQLite values. - Store secrets in Windows Credential Manager or an
appropriate protected store. - Encrypt sensitive cached content if
caching is necessary. - Make notification and email retention
configurable. - Prefer metadata over full content in audit logs. -
Support data deletion and account disconnection. - Use migrations and
database backups for upgrades.

### 9.1 Notification content storage

-   Encrypt title and text separately with AES-256-GCM. Use a new nonce for
    every encryption and store it with its ciphertext.
-   Keep the encryption key in Windows Credential Manager, not in SQLite.
-   Default retention is 7 days, configurable. Delete expired rows at
    startup and on a daily schedule.
-   Offer a "metadata only" setting that stores no title or text.
-   Never write notification content to logs.
-   Store only what Android exposes; redacted content stays redacted.

------------------------------------------------------------------------

## 10. Privacy, consent, and permissions

### 10.1 Permission levels

  -----------------------------------------------------------------------
  Level                   Examples                Policy
  ----------------------- ----------------------- -----------------------
  Connection              Device identity and     Granted during pairing
                          connection state        

  Basic status            Battery/model/status    Explain during setup
                          when exposed            

  Personal information    Notifications, email,   Explicit feature-level
                          files                   authorization

  Sensitive access        Screen capture, camera, Explicit approval for
                          microphone, remote      each session/action as
                          interaction             applicable
  -----------------------------------------------------------------------

### 10.2 Android permissions and platform mechanisms

Potential Android mechanisms include: - Notification access through
`NotificationListenerService`. - User-selected files through Storage
Access Framework. - Shared media through MediaStore. - Screen capture
through MediaProjection and its consent flow. - Battery and device
information through supported Android APIs. - Foreground services where
required by the Android version and service type. - Accessibility
Service only for a legitimate, clearly disclosed use case and in
compliance with Google Play policy if distributed through Play.

Do not request every permission at first launch. Ask when the user
enables a feature, explain why it is needed, and provide a way to
disable it.

### 10.3 Sensitive action confirmation

Require confirmation before: - Starting screen sharing. - Starting
camera or microphone access. - Sending an email or message. - Uploading
or deleting files. - Executing a remote action that changes device
state. - Enabling or extending a remote-control session.

For actions that Android already requires the user to approve, use the
platform consent flow rather than pretending HubDeck can bypass it.

### 10.4 Privacy controls

-   Pause all synchronization.
-   Disconnect a device.
-   Revoke a trusted PC.
-   Disable notification forwarding per app.
-   Disconnect an email account.
-   Clear local cached content.
-   Set automatic retention periods.
-   View recent sensitive actions.

------------------------------------------------------------------------

## 11. Email and WhatsApp integration boundaries

### 11.1 Email

Use direct provider integrations for reliable inbox functionality.

**Gmail initial integration** - OAuth 2.0 authorization. -
Least-privilege scopes where possible. - Gmail API message/thread
retrieval. - Incremental sync using history IDs. - Push notifications
using Gmail's supported watch mechanism, with periodic reconciliation. -
Compose/send/reply through authorized Gmail API operations. - Secure
token storage and revocation.

**Outlook later integration** - Microsoft Graph with user consent. -
Provider-specific subscription/notification and delta synchronization.

Do not treat a phone notification as the source of truth for an email
inbox.

### 11.2 WhatsApp

Supported initial experience: - Receive exposed WhatsApp
notifications. - Display notification preview text if available. - Group
notifications by app/conversation metadata where exposed. - Use
notification reply actions if provided. - Open WhatsApp or its official
linked-device experience.

Out of scope: - Reading all personal WhatsApp chat history through an
unofficial API. - Decrypting WhatsApp data. - Reading private WhatsApp
database files. - Sending messages through undocumented endpoints. -
Guaranteeing access to deleted, muted, hidden, or
notification-suppressed messages.

The interface must label this area **WhatsApp Notifications**, not imply
that it is a full WhatsApp client.

------------------------------------------------------------------------

## 12. UI/UX planning

### 12.1 Main navigation

1.  Overview
2.  Connected Devices
3.  Mobile Devices
4.  Audio Center
5.  Wearables
6.  Peripherals
7.  Notifications
8.  Email Center
9.  WhatsApp Notifications
10. File Manager
11. Screen Mirroring
12. Activity & Security
13. Settings

### 12.2 Dashboard overview

Suggested summary cards: - Connected devices - Active Android sessions -
Bluetooth devices - Wi-Fi sessions - Unread notifications - Email
account connection state - Active file transfers - Active screen-sharing
sessions

### 12.3 Device card

Each card should include: - Device icon and name. - Category and
manufacturer when known. - Wi-Fi/Bluetooth indicator. - Connected
state. - Battery if available. - Last synchronization time. -
Capability/action shortcut. - Detail-page navigation.

### 12.4 Design principles

-   Clean, premium desktop interface.
-   Dark theme for the current Windows foundation, with accessible contrast
    and keyboard navigation.
-   Clear device-state indicators.
-   Avoid clutter and excessive gradients.
-   Use accessible contrast and keyboard navigation.
-   Keep sensitive content hidden until the user opens it.
-   Show active capture/control indicators persistently.
-   Make unavailable actions explain why they are unavailable.

------------------------------------------------------------------------

## 13. API contract outline

The Windows PC is the server. The Android companion is the only network
client and opens every connection.

### 13.1 Android-to-PC HTTPS routes

  Method   Endpoint                                 Purpose
  -------- ---------------------------------------- -------------------------------
  `POST`   `/api/v1/pairing/complete`               Submit pairing token and key
  `POST`   `/api/v1/sessions/challenge`             Request a sign-in challenge
  `POST`   `/api/v1/sessions`                       Open an authenticated session
  `PUT`    `/api/v1/device/capabilities`            Report capabilities
  `POST`   `/api/v1/files/transfers`                Announce a phone-to-PC transfer
  `PUT`    `/api/v1/files/transfers/{id}/content`   Upload file data
  `GET`    `/api/v1/files/transfers/{id}/content`   Download a PC-to-phone file

### 13.2 Secure WebSocket

`/ws/v1/events`, opened by Android.

-   Android to PC: notification, battery, permission, transfer and
    screen-session events.
-   PC to Android: `command.requested`, for example to start a download,
    run a notification action, or request or stop screen sharing.

### 13.3 Desktop UI commands

The React UI calls the Rust core through Tauri commands, not through the
network. These cover starting pairing, listing devices and capabilities,
reading retained notifications, sending commands and revoking trust.

All network routes require authentication and authorization, except
`pairing/complete` (protected by the single-use token) and the sign-in
routes. Sensitive actions require an explicit approval token or session
grant. This is a planning contract; version and document the final schemas
before implementation.

------------------------------------------------------------------------

## 14. Error handling and edge cases

HubDeck must handle:

-   Android phone leaves Wi-Fi range.
-   Windows sleeps or changes networks.
-   Bluetooth device disconnects unexpectedly.
-   Bluetooth device is paired but not connected.
-   Device is connected but does not expose battery data.
-   Android companion is force-stopped.
-   Android battery optimization delays background work.
-   Notification access is revoked.
-   MediaProjection session is stopped by the user or OS.
-   OAuth token expires or is revoked.
-   Gmail push subscription expires and needs renewal.
-   WhatsApp notification contains no preview text.
-   A notification action is no longer available.
-   File transfer is interrupted.
-   Device firmware exposes non-standard GATT behavior.
-   A device advertises a service but does not permit a usable
    connection.
-   Two devices report the same friendly name.

Use stable identifiers where possible. Do not use a friendly name as a
unique device key.

------------------------------------------------------------------------

## 15. Testing strategy

### 15.1 Unit tests

-   Device categorization.
-   Capability-state evaluation.
-   Connection-state transitions.
-   Event deduplication.
-   Permission-policy checks.
-   Sync cursor handling.
-   File-transfer state machine.
-   Command expiry and authorization.

### 15.2 Integration tests

-   Windows Bluetooth enumeration.
-   Bluetooth Classic and BLE device state.
-   Android pairing and reconnect.
-   WebSocket interruption/recovery.
-   Notification forwarding and revocation.
-   Gmail OAuth and incremental synchronization.
-   File transfer with large and interrupted files.
-   MediaProjection start/stop.
-   Audio endpoint selection.

### 15.3 Device compatibility matrix

Test with representative hardware: - Android phone from at least two
manufacturers. - Android tablet. - Smartwatch with standard exposed
services. - Earbuds from different manufacturers. - Bluetooth speaker. -
Keyboard and mouse. - Game controller. - Wi-Fi device with a documented
local API.

Record the Windows version, Android version, Bluetooth adapter, device
firmware, and supported capabilities for each test.

### 15.4 Security tests

-   Unauthorized pairing attempts.
-   Expired/replayed pairing tokens.
-   Wrong or changed server certificate is rejected by Android.
-   Invalid session tokens.
-   Unauthorized command attempts.
-   Revoked permissions.
-   Malformed device events.
-   File path traversal attempts.
-   Oversized payloads.
-   Sensitive data in logs.
-   Local network exposure checks.

------------------------------------------------------------------------

## 16. Performance and reliability requirements

Initial engineering targets (to be validated on representative
hardware):

-   Dashboard should remain responsive with at least 20 registered
    devices.
-   Connection changes should appear within a few seconds when Windows
    reports them.
-   Android notification events should be forwarded promptly while the
    companion session is active.
-   Reconnection should use bounded retries and backoff.
-   File transfer should expose progress and recover safely from
    interruption where possible.
-   Screen mirroring should adapt to network quality and device thermal
    limits.
-   Background monitoring should avoid unnecessary polling and battery
    drain.
-   The app should remain usable when one integration fails.

These are targets, not guaranteed platform limits or Bluetooth
connection guarantees.

------------------------------------------------------------------------

## 17. Development phases and deliverables

Phases 0 to 4 make up the first MVP (section 20). Later phases extend it.

### Phase 0 --- Technical validation

**Purpose:** Prove the highest-risk platform assumptions of the MVP.

Tasks: - Build a Bluetooth enumeration and watcher prototype in Rust with
the `windows` crate. - Confirm the APIs and state available for Classic and
BLE devices. - Create an Android companion proof of concept. - Run a Rust
HTTPS/WSS server with a self-signed certificate and connect from Android
with certificate pinning. - Test NotificationListenerService. - Transfer
one user-selected file. - Validate a standard Bluetooth audio device and a
BLE peripheral.

Deliverables: - Technical spike results. - Compatibility notes. -
Confirmed API choices. - Risk register.

### Phase 1 --- Windows foundation

Tasks: - Create the Tauri + React application. - Build the Rust native
layer. - Add SQLite and migrations. - Implement Bluetooth enumeration and
watchers. - Implement the connected-device registry. - Add basic device
categorization. - Build the initial dashboard.

Deliverables: - Windows development build. - Connected-device dashboard. -
Connection-state tests.

### Phase 2 --- Android companion and secure pairing

Tasks: - Create the Kotlin/Compose app. - Add the PC server and
certificate generation. - Implement QR pairing with certificate pinning. -
Establish the WSS session. - Implement device identity and revocation. -
Report capability and permission states. - Add reconnect and stale-state
handling.

Deliverables: - Paired Android device appears in HubDeck. - Privacy page
with disconnect/revoke. - Pairing, pinning and reconnect tests.

### Phase 3 --- Basic file transfer

Tasks: - Add the SAF file picker. - Send a selected file from phone to PC
over the pinned connection. - Validate filename and size. - Show progress,
cancel and failure.

Deliverables: - Working single-file transfer. - Interrupted-transfer and
path-traversal tests.

### Phase 4 --- Live notifications (MVP complete)

Tasks: - Implement the notification listener. - Add per-app selection. -
Forward events to Windows. - Add encrypted history and retention. - Add
pause/revoke controls.

Deliverables: - Live notification center. - Permission and privacy tests. -
MVP release.

### Phase 5 --- Device intelligence

Tasks: - Extend the capability registry. - Add audio endpoint integration.
- Add standard BLE/GATT inspection. - Add device detail pages and
capability-driven actions. - Add supported notification actions.

Deliverables: - Dynamic device cards and detail views. - Compatibility
report.

### Phase 6 --- Email and WhatsApp experience

Tasks: - Implement Gmail OAuth. - Implement inbox and thread views. -
Implement compose/reply with confirmation. - Add incremental sync. - Add
WhatsApp notification presentation and supported replies. - Clearly label
integration limitations.

Deliverables: - Email Center. - WhatsApp Notifications view. - Token and
content-retention controls.

### Phase 7 --- Advanced files and remote access

Tasks: - Add PC-to-phone transfer, folders, queue, pause and recovery. -
Implement MediaProjection screen sharing. - Add session approval, status
indicator and stop control. - Evaluate remote-input mechanisms separately.

Deliverables: - File Manager. - Screen Mirroring. - Remote-access security
review.

### Phase 8 --- Peripheral integrations and polish

Tasks: - Improve audio controls. - Add compatible wearable integrations. -
Add keyboard/mouse/controller status. - Add documented manufacturer
adapters only. - Improve accessibility, themes, startup, logging and
diagnostics. - Run compatibility and security testing.

Deliverables: - Release candidate. - Compatibility matrix. - User
documentation. - Installer and update plan.

------------------------------------------------------------------------

## 18. Suggested implementation order for the first two weeks

This is a suggested sequence, not a fixed deadline.

  Work session   Focus                                    Output
  -------------- ---------------------------------------- -------------------------------
  1              Repository, architecture and toolchain   Project skeleton
  2              Bluetooth enumeration (Rust)             Device list prototype
  3              Connection-state monitoring              Live state updates
  4              SQLite registry and models               Persistent device records
  5              Tauri dashboard                          Initial connected-device UI
  6              Android companion skeleton               Android app starts
  7              Pairing with certificate pinning         Trusted local pairing
  8              PC server and WSS protocol               Android-to-Windows events
  9              Basic file transfer                      One file from phone to PC
  10             Notification listener and tests          End-to-end prototype

------------------------------------------------------------------------

## 19. Key technical risks and mitigations

  -----------------------------------------------------------------------
  Risk                    Impact                  Mitigation
  ----------------------- ----------------------- -----------------------
  Device APIs differ by   Uneven features         Capability adapters and
  manufacturer                                    compatibility matrix

  Windows does not expose Incomplete device       Show
  all Bluetooth metadata  details                 unknown/unavailable
                                                  instead of guessing

  Android background      Delayed synchronization Foreground service when
  restrictions                                    justified, reconnect
                                                  and stale-state
                                                  indicators

  WhatsApp personal API   No full inbox           Notification actions
  restrictions            integration             and official
                                                  linked-device paths

  Notification privacy    Missing message         Explain Android
  settings                previews                notification settings

  Screen capture consent  User must approve       Native MediaProjection
                          sessions                flow

  Proprietary wearable    Limited control         Standard GATT first,
  protocols                                       vendor integration only
                                                  if documented

  OAuth token compromise  Account exposure        Secure token storage,
                                                  minimal scopes and
                                                  revocation

  Local network attack    Unauthorized access     TLS, pairing,
                                                  authentication and
                                                  command authorization

  Scope expansion         Long delivery time      Phase-based releases
                                                  and explicit acceptance
                                                  criteria
  -----------------------------------------------------------------------

------------------------------------------------------------------------

## 20. Definition of done for the first MVP

The first MVP should be considered complete when:

-   [ ] HubDeck launches on Windows.
-   [ ] It lists currently connected supported Bluetooth devices.
-   [ ] It distinguishes paired from connected devices.
-   [ ] It monitors device connection/disconnection events.
-   [ ] It categorizes devices when reliable information is available.
-   [ ] It pairs an Android phone by QR code, and Android pins the PC
    certificate.
-   [ ] It maintains and reports an authenticated session.
-   [ ] It receives Android notifications with user permission.
-   [ ] It stores notification history encrypted, with automatic expiry.
-   [ ] It displays capability and permission states accurately.
-   [ ] It transfers one user-selected file from phone to PC.
-   [ ] It has a privacy page with disconnect/revoke controls.
-   [ ] It does not expose sensitive services without authentication.
-   [ ] It handles lost connections without showing stale data as live.

Email, WhatsApp notification actions, screen mirroring, and advanced
peripheral control can follow as later MVP extensions. Do not delay the
foundation by attempting every integration at once.

------------------------------------------------------------------------

## 21. Final product definition

**HubDeck** is a Windows-centered universal wireless device management
and personal integration platform. It discovers currently connected
supported devices over Wi-Fi and Bluetooth, identifies their
capabilities, and provides a unified dashboard for device status,
peripheral controls, Android notifications, authorized email
integration, supported WhatsApp notification actions, file transfer, and
user-approved remote phone access.

It uses a Windows desktop application, a native Windows integration
layer written in Rust, and an optional Android companion agent. Its architecture is
modular, event-driven, capability-based, privacy-conscious, and designed
to expand through documented device integrations.

**Product motto:** One PC. Every connected device. One HubDeck.
