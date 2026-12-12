use serde::Serialize;
use std::collections::HashSet;
use windows::Devices::Bluetooth::{BluetoothDevice, BluetoothLEDevice};
use windows::Devices::Enumeration::{DeviceInformation, DeviceInformationCollection};
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PairedBluetoothDevice {
    id: String,
    name: String,
    transport: &'static str,
}

struct WinRtApartment;

impl Drop for WinRtApartment {
    fn drop(&mut self) {
        unsafe { RoUninitialize() };
    }
}

fn collect_paired_devices(
    selector: windows::core::HSTRING,
    transport: &'static str,
    devices: &mut Vec<PairedBluetoothDevice>,
    seen_ids: &mut HashSet<String>,
) -> Result<(), String> {
    let collection: DeviceInformationCollection =
        DeviceInformation::FindAllAsyncAqsFilter(&selector)
            .map_err(|error| format!("Could not start {transport} enumeration: {error}"))?
            .join()
            .map_err(|error| format!("Could not finish {transport} enumeration: {error}"))?;

    let count = collection
        .Size()
        .map_err(|error| format!("Could not read {transport} device count: {error}"))?;

    for index in 0..count {
        let device = collection
            .GetAt(index)
            .map_err(|error| format!("Could not read {transport} device {index}: {error}"))?;
        let id = device
            .Id()
            .map_err(|error| format!("Could not read {transport} device identity: {error}"))?
            .to_string();
        if !seen_ids.insert(id.clone()) {
            continue;
        }
        let name = device
            .Name()
            .map_err(|error| {
                format!("Could not read name for a paired {transport} device: {error}")
            })?
            .to_string();
        devices.push(PairedBluetoothDevice {
            id,
            name,
            transport,
        });
    }
    Ok(())
}

fn enumerate_paired_bluetooth_devices() -> Result<Vec<PairedBluetoothDevice>, String> {
    unsafe { RoInitialize(RO_INIT_MULTITHREADED) }
        .map_err(|error| format!("Windows Runtime initialization failed: {error}"))?;
    let _apartment = WinRtApartment;

    let classic_selector = BluetoothDevice::GetDeviceSelectorFromPairingState(true)
        .map_err(|error| format!("Could not create paired Bluetooth Classic selector: {error}"))?;
    let ble_selector = BluetoothLEDevice::GetDeviceSelectorFromPairingState(true)
        .map_err(|error| format!("Could not create paired Bluetooth LE selector: {error}"))?;

    let mut devices = Vec::new();
    let mut seen_ids = HashSet::new();
    collect_paired_devices(
        classic_selector,
        "Bluetooth Classic",
        &mut devices,
        &mut seen_ids,
    )?;
    collect_paired_devices(
        ble_selector,
        "Bluetooth Low Energy",
        &mut devices,
        &mut seen_ids,
    )?;
    devices.sort_by_key(|device| device.name.to_lowercase());
    Ok(devices)
}

#[tauri::command]
async fn list_paired_bluetooth_devices() -> Result<Vec<PairedBluetoothDevice>, String> {
    tauri::async_runtime::spawn_blocking(enumerate_paired_bluetooth_devices)
        .await
        .map_err(|error| format!("Bluetooth enumeration worker failed: {error}"))?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![list_paired_bluetooth_devices])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
