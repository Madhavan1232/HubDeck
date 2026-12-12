pub mod devices;
#[cfg(windows)]
mod platform {
    pub mod windows_bluetooth;
}

use devices::DeviceRegistry;
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DeviceListResponse {
    devices: Vec<devices::Device>,
}

#[tauri::command]
async fn list_bluetooth_devices() -> Result<DeviceListResponse, String> {
    #[cfg(windows)]
    let registry = {
        let platform = platform::windows_bluetooth::WindowsBluetoothPlatform;
        tauri::async_runtime::spawn_blocking(move || DeviceRegistry::from_platform(&platform))
            .await
            .map_err(|error| format!("Bluetooth enumeration worker failed: {error}"))??
    };

    #[cfg(not(windows))]
    let registry =
        return Err("Bluetooth enumeration is currently supported on Windows only".into());

    Ok(DeviceListResponse {
        devices: registry.devices().to_vec(),
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![list_bluetooth_devices])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
