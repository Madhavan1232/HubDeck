use windows::Devices::Bluetooth::{BluetoothDevice, BluetoothLEDevice};
use windows::Devices::Enumeration::{DeviceInformation, DeviceInformationCollection};
use windows::Foundation::IPropertyValue;
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize};
use windows::core::{HSTRING, IInspectable, Interface};
use windows_collections::{IIterable, IMapView};

use crate::devices::{
    BluetoothObservation, BluetoothPlatform, BluetoothTransport, ConnectionState,
};

pub struct WindowsBluetoothPlatform;

struct WinRtApartment;

impl Drop for WinRtApartment {
    fn drop(&mut self) {
        unsafe { RoUninitialize() };
    }
}

impl BluetoothPlatform for WindowsBluetoothPlatform {
    fn enumerate_paired_devices(&self) -> Result<Vec<BluetoothObservation>, String> {
        unsafe { RoInitialize(RO_INIT_MULTITHREADED) }
            .map_err(|error| format!("Windows Runtime initialization failed: {error}"))?;
        let _apartment = WinRtApartment;

        let classic_selector = BluetoothDevice::GetDeviceSelectorFromPairingState(true)
            .map_err(|error| format!("Could not create paired Classic selector: {error}"))?;
        let ble_selector = BluetoothLEDevice::GetDeviceSelectorFromPairingState(true)
            .map_err(|error| format!("Could not create paired BLE selector: {error}"))?;

        let mut observations = Vec::new();
        collect_transport(
            classic_selector,
            BluetoothTransport::BluetoothClassic,
            &mut observations,
        )?;
        collect_transport(
            ble_selector,
            BluetoothTransport::BluetoothLowEnergy,
            &mut observations,
        )?;
        Ok(observations)
    }
}

fn collect_transport(
    selector: HSTRING,
    transport: BluetoothTransport,
    observations: &mut Vec<BluetoothObservation>,
) -> Result<(), String> {
    let requested_properties = vec![
        HSTRING::from("System.Devices.Aep.DeviceAddress"),
        HSTRING::from("System.Devices.Aep.IsConnected"),
    ];
    let requested_properties: IIterable<HSTRING> = requested_properties.into();
    let collection: DeviceInformationCollection =
        DeviceInformation::FindAllAsyncAqsFilterAndAdditionalProperties(
            &selector,
            &requested_properties,
        )
        .map_err(|error| format!("Could not start {transport:?} enumeration: {error}"))?
        .join()
        .map_err(|error| format!("Could not finish {transport:?} enumeration: {error}"))?;
    let count = collection
        .Size()
        .map_err(|error| format!("Could not read {transport:?} device count: {error}"))?;

    for index in 0..count {
        let info = collection
            .GetAt(index)
            .map_err(|error| format!("Could not read {transport:?} device {index}: {error}"))?;
        let id = info
            .Id()
            .map_err(|error| format!("Could not read {transport:?} device ID: {error}"))?;
        let name = info
            .Name()
            .map_err(|error| format!("Could not read {transport:?} device name: {error}"))?
            .to_string();
        let properties = info.Properties().map_err(|error| {
            format!("Could not read {transport:?} properties for {id}: {error}")
        })?;

        let bluetooth_address = property_string(&properties, "System.Devices.Aep.DeviceAddress")
            .and_then(parse_bluetooth_address);
        let (connection_state, connection_state_reason) =
            match property_bool(&properties, "System.Devices.Aep.IsConnected") {
                Some(true) => (ConnectionState::Connected, None),
                Some(false) => (ConnectionState::Disconnected, None),
                None => (
                    ConnectionState::Unknown,
                    Some("Windows did not return System.Devices.Aep.IsConnected".to_owned()),
                ),
            };

        observations.push(BluetoothObservation {
            platform_id: id.to_string(),
            bluetooth_address,
            name,
            transport,
            paired: true,
            connection_state,
            connection_state_reason,
        });
    }
    Ok(())
}

fn property_bool(properties: &IMapView<HSTRING, IInspectable>, key: &str) -> Option<bool> {
    let value = properties.Lookup(&HSTRING::from(key)).ok()?;
    value.cast::<IPropertyValue>().ok()?.GetBoolean().ok()
}

fn property_string(properties: &IMapView<HSTRING, IInspectable>, key: &str) -> Option<String> {
    let value = properties.Lookup(&HSTRING::from(key)).ok()?;
    value
        .cast::<IPropertyValue>()
        .ok()?
        .GetString()
        .ok()
        .map(|value| value.to_string())
}

fn parse_bluetooth_address(address: String) -> Option<u64> {
    let compact: String = address
        .chars()
        .filter(|character| character.is_ascii_hexdigit())
        .collect();
    u64::from_str_radix(&compact, 16).ok()
}
