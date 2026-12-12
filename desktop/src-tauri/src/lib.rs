pub mod devices;
pub mod storage;
#[cfg(windows)]
mod platform {
    pub mod windows_bluetooth;
}

use devices::{BluetoothPlatform, DeviceRegistry};
use serde::Serialize;
use std::sync::Arc;
use tauri::Emitter;
use tauri::Manager;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DeviceListResponse {
    devices: Vec<devices::Device>,
    diagnostics: Vec<devices::DeviceConnectionLog>,
    adapter_state: devices::BluetoothAdapterState,
    empty_message: String,
}

#[tauri::command]
async fn list_bluetooth_devices(app: tauri::AppHandle) -> Result<DeviceListResponse, String> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("Could not locate HubDeck app data directory: {error}"))?;
    std::fs::create_dir_all(&app_data_dir)
        .map_err(|error| format!("Could not create HubDeck app data directory: {error}"))?;
    let database_path = app_data_dir.join("hubdeck.sqlite");

    #[cfg(windows)]
    let (registry, adapter_state) = {
        let platform = platform::windows_bluetooth::WindowsBluetoothPlatform;
        tauri::async_runtime::spawn_blocking(move || {
            let mut store = storage::DeviceStore::open(database_path)?;
            let state = platform.adapter_state();
            if state != devices::BluetoothAdapterState::On {
                return Ok::<(DeviceRegistry, devices::BluetoothAdapterState), String>((
                    DeviceRegistry::default(),
                    state,
                ));
            }
            let mut registry = DeviceRegistry::from_platform(&platform)?;
            store.save_devices(registry.devices())?;
            registry.apply_saved_selections(&store.selected_device_ids()?);
            Ok((registry, state))
        })
        .await
        .map_err(|error| format!("Bluetooth enumeration worker failed: {error}"))??
    };

    #[cfg(not(windows))]
    let registry =
        return Err("Bluetooth enumeration is currently supported on Windows only".into());

    Ok(DeviceListResponse {
        devices: registry.connected_devices(),
        diagnostics: registry.connection_logs(),
        empty_message: if adapter_state == devices::BluetoothAdapterState::On
            && !registry.devices().is_empty()
        {
            "No connected devices".to_owned()
        } else {
            adapter_state.empty_message().to_owned()
        },
        adapter_state,
    })
}

#[tauri::command]
async fn start_bluetooth_watchers(app: tauri::AppHandle) -> Result<(), String> {
    #[cfg(windows)]
    {
        let platform = platform::windows_bluetooth::WindowsBluetoothPlatform;
        let app_handle = app.clone();
        tauri::async_runtime::spawn_blocking(move || {
            platform.start_watchers(Arc::new(move || {
                let _ = app_handle.emit("bluetooth-devices-updated", ());
            }))
        })
        .await
        .map_err(|error| format!("Bluetooth watcher worker failed: {error}"))?
    }

    #[cfg(not(windows))]
    {
        let _ = app;
        Err("Bluetooth watchers are currently supported on Windows only".into())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            list_bluetooth_devices,
            start_bluetooth_watchers
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
