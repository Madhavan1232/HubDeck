pub mod devices;
pub mod storage;
#[cfg(windows)]
mod platform {
    pub mod windows_bluetooth;
    pub mod windows_usb;
}

use devices::{BluetoothPlatform, DeviceRegistry, UsbPlatform};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::Emitter;
use tauri::Manager;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DeviceListResponse {
    devices: Vec<devices::Device>,
    usb_devices: Vec<devices::Device>,
    adapter_state: devices::BluetoothAdapterState,
}

fn device_database_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("Could not locate HubDeck app data directory: {error}"))?;
    std::fs::create_dir_all(&app_data_dir)
        .map_err(|error| format!("Could not create HubDeck app data directory: {error}"))?;
    Ok(app_data_dir.join("hubdeck.sqlite"))
}

#[tauri::command]
async fn list_devices(app: tauri::AppHandle) -> Result<DeviceListResponse, String> {
    let database_path = device_database_path(&app)?;

    #[cfg(windows)]
    let (registry, usb_registry, adapter_state) = {
        let bluetooth_platform = platform::windows_bluetooth::WindowsBluetoothPlatform;
        let usb_platform = platform::windows_usb::WindowsUsbPlatform;
        tauri::async_runtime::spawn_blocking(move || {
            let mut store = storage::DeviceStore::open(database_path)?;
            let state = bluetooth_platform.adapter_state();
            let registry = if state == devices::BluetoothAdapterState::On {
                let registry = DeviceRegistry::from_platform(&bluetooth_platform)?;
                store.save_devices(registry.devices())?;
                registry
            } else {
                DeviceRegistry::default()
            };
            let usb_registry =
                DeviceRegistry::from_usb_observations(usb_platform.enumerate_usb_devices()?);
            Ok::<_, String>((registry, usb_registry, state))
        })
        .await
        .map_err(|error| format!("Device enumeration worker failed: {error}"))??
    };

    #[cfg(not(windows))]
    let (registry, usb_registry, adapter_state) = {
        let _ = database_path;
        return Err("Device enumeration is currently supported on Windows only".into());
    };

    Ok(DeviceListResponse {
        devices: registry.connected_devices(),
        usb_devices: usb_registry.connected_devices(),
        adapter_state,
    })
}

#[tauri::command]
async fn start_device_watchers(app: tauri::AppHandle) -> Result<(), String> {
    #[cfg(windows)]
    {
        let platform = platform::windows_bluetooth::WindowsBluetoothPlatform;
        let app_handle = app.clone();
        tauri::async_runtime::spawn_blocking(move || {
            platform.start_watchers(Arc::new(move || {
                let _ = app_handle.emit("devices-updated", ());
            }))
        })
        .await
        .map_err(|error| format!("Device watcher worker failed: {error}"))?
    }

    #[cfg(not(windows))]
    {
        let _ = app;
        Err("Device watchers are currently supported on Windows only".into())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            list_devices,
            start_device_watchers
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
