use windows::Devices::Bluetooth::GenericAttributeProfile::GattCommunicationStatus;
use windows::Devices::Bluetooth::{
    BluetoothCacheMode, BluetoothConnectionStatus, BluetoothDevice, BluetoothLEDevice,
};
use windows::Devices::Enumeration::{DeviceInformation, DeviceInformationCollection};
use windows::Foundation::IPropertyValue;
use windows::Storage::Streams::DataReader;
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    CM_DEVNODE_STATUS_FLAGS, CM_GETIDLIST_FILTER_PRESENT, CM_Get_DevNode_PropertyW,
    CM_Get_DevNode_Status, CM_Get_Device_ID_List_SizeW, CM_Get_Device_ID_ListW,
    CM_LOCATE_DEVNODE_NORMAL, CM_Locate_DevNodeW, CR_SUCCESS, DN_DEVICE_DISCONNECTED, DN_STARTED,
};
use windows::Win32::Devices::Properties::{DEVPROP_TYPE_BYTE, DEVPROPTYPE};
use windows::Win32::Foundation::DEVPROPKEY;
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize};
use windows::core::{GUID, HSTRING, IInspectable, Interface, PCWSTR};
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
        let aep_connected = property_bool(&properties, "System.Devices.Aep.IsConnected");
        let direct_connection_state = read_bluetooth_connection_status(&id, transport);
        let pnp_connected = bluetooth_address.and_then(read_pnp_connection_state);
        let (connection_state, connection_state_reason) =
            resolve_connection_state(direct_connection_state, pnp_connected, aep_connected);
        let battery_reading = if connection_state == ConnectionState::Connected {
            match transport {
                BluetoothTransport::BluetoothClassic => {
                    bluetooth_address.and_then(read_classic_battery_percent)
                }
                BluetoothTransport::BluetoothLowEnergy => read_ble_battery_percent(&id),
            }
        } else {
            None
        };

        observations.push(BluetoothObservation {
            platform_id: id.to_string(),
            bluetooth_address,
            name,
            transport,
            paired: true,
            connection_state,
            connection_state_reason,
            battery_reading,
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

fn read_bluetooth_connection_status(
    device_id: &HSTRING,
    transport: BluetoothTransport,
) -> Option<ConnectionState> {
    let status = match transport {
        BluetoothTransport::BluetoothClassic => BluetoothDevice::FromIdAsync(device_id)
            .ok()?
            .join()
            .ok()?
            .ConnectionStatus()
            .ok()?,
        BluetoothTransport::BluetoothLowEnergy => BluetoothLEDevice::FromIdAsync(device_id)
            .ok()?
            .join()
            .ok()?
            .ConnectionStatus()
            .ok()?,
    };
    Some(match status {
        BluetoothConnectionStatus::Connected => ConnectionState::Connected,
        BluetoothConnectionStatus::Disconnected => ConnectionState::Disconnected,
        _ => ConnectionState::Unknown,
    })
}

fn resolve_connection_state(
    direct_status: Option<ConnectionState>,
    pnp_connected: Option<bool>,
    aep_connected: Option<bool>,
) -> (ConnectionState, Option<String>) {
    if let Some(pnp_connected) = pnp_connected {
        let pnp_state = if pnp_connected {
            ConnectionState::Connected
        } else {
            ConnectionState::Disconnected
        };
        return match direct_status {
            Some(direct_state @ (ConnectionState::Connected | ConnectionState::Disconnected))
                if direct_state != pnp_state =>
            {
                (
                    ConnectionState::Unknown,
                    Some("Windows Bluetooth and PnP connection states disagree".into()),
                )
            }
            _ => (pnp_state, None),
        };
    }
    if let Some(state @ (ConnectionState::Connected | ConnectionState::Disconnected)) =
        direct_status
    {
        return (state, None);
    }
    match aep_connected {
        Some(false) => (ConnectionState::Disconnected, None),
        Some(true) => (
            ConnectionState::Unknown,
            Some("Windows' cached AEP state was not corroborated by a live device node".into()),
        ),
        None => (
            ConnectionState::Unknown,
            Some("Windows did not return a current Bluetooth connection status".into()),
        ),
    }
}

fn parse_bluetooth_address(address: String) -> Option<u64> {
    let compact: String = address
        .chars()
        .filter(|character| character.is_ascii_hexdigit())
        .collect();
    u64::from_str_radix(&compact, 16).ok()
}

fn read_ble_battery_percent(device_id: &HSTRING) -> Option<i32> {
    let device = BluetoothLEDevice::FromIdAsync(device_id)
        .ok()?
        .join()
        .ok()?;
    let battery_service = GUID::from_u128(0x0000180F00001000800000805F9B34FB);
    let battery_level = GUID::from_u128(0x00002A1900001000800000805F9B34FB);
    let services = device
        .GetGattServicesForUuidWithCacheModeAsync(battery_service, BluetoothCacheMode::Uncached)
        .ok()?
        .join()
        .ok()?;
    if services.Status().ok()? != GattCommunicationStatus::Success {
        return None;
    }
    let service = services.Services().ok()?.GetAt(0).ok()?;
    let characteristics = service
        .GetCharacteristicsForUuidWithCacheModeAsync(battery_level, BluetoothCacheMode::Uncached)
        .ok()?
        .join()
        .ok()?;
    if characteristics.Status().ok()? != GattCommunicationStatus::Success {
        return None;
    }
    let characteristic = characteristics.Characteristics().ok()?.GetAt(0).ok()?;
    let result = characteristic
        .ReadValueWithCacheModeAsync(BluetoothCacheMode::Uncached)
        .ok()?
        .join()
        .ok()?;
    if result.Status().ok()? != GattCommunicationStatus::Success {
        return None;
    }
    let value = result.Value().ok()?;
    if value.Length().ok()? != 1 {
        return None;
    }
    Some(DataReader::FromBuffer(&value).ok()?.ReadByte().ok()? as i32)
}

fn enumerate_present_pnp_ids() -> Option<Vec<String>> {
    let mut buffer_length = 0;
    let flags = CM_GETIDLIST_FILTER_PRESENT;
    if unsafe {
        CM_Get_Device_ID_List_SizeW(&mut buffer_length, PCWSTR::null(), flags) != CR_SUCCESS
    } || buffer_length == 0
    {
        return None;
    }
    let mut device_ids = vec![0u16; buffer_length as usize];
    if unsafe { CM_Get_Device_ID_ListW(PCWSTR::null(), &mut device_ids, flags) } != CR_SUCCESS {
        return None;
    }
    Some(
        device_ids
            .split(|unit| *unit == 0)
            .take_while(|part| !part.is_empty())
            .map(String::from_utf16_lossy)
            .collect(),
    )
}

fn locate_present_node(instance_id: &str) -> Option<(u32, CM_DEVNODE_STATUS_FLAGS)> {
    let id = HSTRING::from(instance_id);
    let mut devinst = 0;
    if unsafe { CM_Locate_DevNodeW(&mut devinst, &id, CM_LOCATE_DEVNODE_NORMAL) } != CR_SUCCESS {
        return None;
    }
    let mut node_status = CM_DEVNODE_STATUS_FLAGS(0);
    let mut problem = Default::default();
    if unsafe { CM_Get_DevNode_Status(&mut node_status, &mut problem, devinst, 0) } != CR_SUCCESS {
        return None;
    }
    Some((devinst, node_status))
}

fn pnp_node_is_connected(status: CM_DEVNODE_STATUS_FLAGS) -> bool {
    status.0 & DN_STARTED.0 != 0 && status.0 & DN_DEVICE_DISCONNECTED.0 == 0
}

fn read_pnp_connection_state(address: u64) -> Option<bool> {
    let ids = enumerate_present_pnp_ids()?;
    let matching = ids
        .iter()
        .filter(|id| id.to_ascii_uppercase().starts_with("BTH"))
        .filter(|id| pnp_instance_id_matches_address(id, address));
    let mut found = false;
    let mut connected = false;
    for id in matching {
        found = true;
        if locate_present_node(id).is_some_and(|(_, status)| pnp_node_is_connected(status)) {
            connected = true;
        }
    }
    found.then_some(connected)
}

/// Windows does not document this property key. Keep its use inside the
/// Windows Bluetooth adapter; it is the byte Windows publishes on Bluetooth
/// service nodes such as Hands-Free. Each candidate is matched by address.
fn read_classic_battery_percent(address: u64) -> Option<i32> {
    let ids = enumerate_present_pnp_ids()?;
    let mut matching_values = Vec::new();
    for instance_id in ids {
        if !instance_id.to_ascii_uppercase().starts_with("BTH")
            || !pnp_instance_id_matches_address(&instance_id, address)
        {
            continue;
        }

        let Some((devinst, status)) = locate_present_node(&instance_id) else {
            continue;
        };
        if !pnp_node_is_connected(status) {
            continue;
        }

        let key = DEVPROPKEY {
            fmtid: GUID::from_u128(0x104EA3196EE24701BD478DDBF425BBE5),
            pid: 2,
        };
        let mut property_type = DEVPROPTYPE(0);
        let mut property_size = 1;
        let mut property_value = [0u8; 1];
        let result = unsafe {
            CM_Get_DevNode_PropertyW(
                devinst,
                &key,
                &mut property_type,
                Some(property_value.as_mut_ptr()),
                &mut property_size,
                0,
            )
        };
        if result == CR_SUCCESS && property_type == DEVPROP_TYPE_BYTE && property_size == 1 {
            matching_values.push(property_value[0]);
        }
    }

    let first = *matching_values.first()?;
    matching_values
        .iter()
        .all(|value| *value == first)
        .then_some(first as i32)
}

fn pnp_instance_id_matches_address(instance_id: &str, address: u64) -> bool {
    let id = instance_id.to_ascii_uppercase();
    let address = format!("{address:012X}");
    id.as_bytes().windows(12).enumerate().any(|(start, bytes)| {
        if bytes != address.as_bytes() {
            return false;
        }
        let before_is_hex = start > 0 && (id.as_bytes()[start - 1] as char).is_ascii_hexdigit();
        let end = start + 12;
        let after_is_hex = end < id.len() && (id.as_bytes()[end] as char).is_ascii_hexdigit();
        !before_is_hex && !after_is_hex
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disconnected_pnp_status_overrides_stale_aep_connected_value() {
        assert_eq!(
            resolve_connection_state(None, Some(false), Some(true)).0,
            ConnectionState::Disconnected
        );
    }

    #[test]
    fn conflicting_live_sources_report_unknown() {
        let (state, reason) =
            resolve_connection_state(Some(ConnectionState::Connected), Some(false), Some(true));
        assert_eq!(state, ConnectionState::Unknown);
        assert!(reason.is_some());
    }

    #[test]
    fn uncorroborated_aep_connected_value_is_not_trusted() {
        assert_eq!(
            resolve_connection_state(None, None, Some(true)).0,
            ConnectionState::Unknown
        );
    }

    #[test]
    fn related_pnp_node_matches_by_bluetooth_address() {
        assert!(pnp_instance_id_matches_address(
            r"BTHENUM\{0000111E-0000-1000-8000-00805F9B34FB}\8&2eee4740&0&C4600A4EFDCC_C00000000",
            0xC4600A4EFDCC,
        ));
        assert!(!pnp_instance_id_matches_address(
            r"BTHENUM\Dev_407218217D09\8&2eee4740&0&BluetoothDevice_407218217D09",
            0xC4600A4EFDCC,
        ));
    }
}
