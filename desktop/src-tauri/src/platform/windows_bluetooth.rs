use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use windows::Devices::Bluetooth::GenericAttributeProfile::GattCommunicationStatus;
use windows::Devices::Bluetooth::{
    BluetoothCacheMode, BluetoothConnectionStatus, BluetoothDevice, BluetoothLEDevice,
};
use windows::Devices::Enumeration::{
    DeviceInformation, DeviceInformationCollection, DeviceInformationUpdate, DeviceWatcher,
};
use windows::Devices::Radios::{Radio, RadioKind, RadioState};
use windows::Foundation::{IPropertyValue, TypedEventHandler};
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

static WATCHERS_RUNNING: AtomicBool = AtomicBool::new(false);

use crate::devices::{
    BluetoothAdapterState, BluetoothObservation, BluetoothPlatform, BluetoothTransport,
    ConnectionState, DeviceCategory, EndpointConnectionDiagnostics,
};
use crate::platform::windows_usb::USB_DEVICE_SELECTORS;

pub struct WindowsBluetoothPlatform;

struct WinRtApartment;

impl Drop for WinRtApartment {
    fn drop(&mut self) {
        unsafe { RoUninitialize() };
    }
}

impl BluetoothPlatform for WindowsBluetoothPlatform {
    fn adapter_state(&self) -> BluetoothAdapterState {
        match read_bluetooth_radio_state() {
            Ok(Some(true)) => BluetoothAdapterState::On,
            Ok(Some(false)) => BluetoothAdapterState::Off,
            Ok(None) => BluetoothAdapterState::NoAdapter,
            Err(()) => BluetoothAdapterState::Unavailable,
        }
    }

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

    fn start_watchers(&self, on_change: Arc<dyn Fn() + Send + Sync>) -> Result<(), String> {
        if WATCHERS_RUNNING
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return Ok(());
        }

        let (ready_sender, ready_receiver) = mpsc::sync_channel(1);
        let thread_result = std::thread::Builder::new()
            .name("hubdeck-bluetooth-watchers".into())
            .spawn(move || {
                if let Err(error) = unsafe { RoInitialize(RO_INIT_MULTITHREADED) } {
                    WATCHERS_RUNNING.store(false, Ordering::Release);
                    let _ = ready_sender.send(Err(format!(
                        "Windows Runtime initialization failed: {error}"
                    )));
                    return;
                }
                let _apartment = WinRtApartment;
                match install_watchers(on_change) {
                    Ok((_device_watchers, _radio_watchers)) => {
                        let _ = ready_sender.send(Ok(()));
                        loop {
                            std::thread::park();
                        }
                    }
                    Err(error) => {
                        WATCHERS_RUNNING.store(false, Ordering::Release);
                        let _ = ready_sender.send(Err(error));
                    }
                }
            })
            .map_err(|error| {
                WATCHERS_RUNNING.store(false, Ordering::Release);
                format!("Could not start Bluetooth watcher thread: {error}")
            })?;
        drop(thread_result);

        ready_receiver
            .recv_timeout(std::time::Duration::from_secs(10))
            .map_err(|error| format!("Bluetooth watchers did not start: {error}"))?
    }
}

fn install_watchers(
    on_change: Arc<dyn Fn() + Send + Sync>,
) -> Result<(Vec<DeviceWatcher>, Vec<Radio>), String> {
    let requested_properties: IIterable<HSTRING> = vec![
        HSTRING::from("System.Devices.Aep.DeviceAddress"),
        HSTRING::from("System.Devices.Aep.IsConnected"),
        HSTRING::from("System.Devices.Aep.Bluetooth.Cod.Major"),
        HSTRING::from("System.Devices.Aep.Bluetooth.Cod.Minor"),
        HSTRING::from("System.Devices.Aep.Bluetooth.Le.Appearance.Category"),
    ]
    .into();
    let selectors = [
        BluetoothDevice::GetDeviceSelectorFromPairingState(true)
            .map_err(|error| format!("Could not create Classic watcher selector: {error}"))?,
        BluetoothLEDevice::GetDeviceSelectorFromPairingState(true)
            .map_err(|error| format!("Could not create BLE watcher selector: {error}"))?,
    ];

    let mut device_watchers = Vec::with_capacity(selectors.len() + USB_DEVICE_SELECTORS.len());
    for selector in selectors {
        let watcher = DeviceInformation::CreateWatcherAqsFilterAndAdditionalProperties(
            &selector,
            &requested_properties,
        )
        .map_err(|error| format!("Could not create Bluetooth device watcher: {error}"))?;

        let changed = on_change.clone();
        watcher
            .Added(&TypedEventHandler::<DeviceWatcher, DeviceInformation>::new(
                move |_, _| {
                    changed();
                    Ok(())
                },
            ))
            .map_err(|error| {
                format!("Could not subscribe to Bluetooth device additions: {error}")
            })?;

        let changed = on_change.clone();
        watcher
            .Updated(
                &TypedEventHandler::<DeviceWatcher, DeviceInformationUpdate>::new(move |_, _| {
                    changed();
                    Ok(())
                }),
            )
            .map_err(|error| format!("Could not subscribe to Bluetooth device updates: {error}"))?;

        let changed = on_change.clone();
        watcher
            .Removed(
                &TypedEventHandler::<DeviceWatcher, DeviceInformationUpdate>::new(move |_, _| {
                    changed();
                    Ok(())
                }),
            )
            .map_err(|error| {
                format!("Could not subscribe to Bluetooth device removals: {error}")
            })?;

        watcher
            .Start()
            .map_err(|error| format!("Could not start Bluetooth device watcher: {error}"))?;
        device_watchers.push(watcher);
    }

    let usb_properties: IIterable<HSTRING> = vec![
        HSTRING::from("System.Devices.ContainerId"),
        HSTRING::from("System.Devices.DeviceInstanceId"),
        HSTRING::from("System.Devices.InterfaceEnabled"),
        HSTRING::from("System.Devices.InLocalMachineContainer"),
        HSTRING::from("System.Devices.Connected"),
        HSTRING::from("System.Devices.LocalMachine"),
        HSTRING::from("System.Devices.CategoryIds"),
    ]
    .into();
    for selector in USB_DEVICE_SELECTORS {
        let selector = HSTRING::from(selector);
        let usb_watcher = DeviceInformation::CreateWatcherWithKindAqsFilterAndAdditionalProperties(
            &selector,
            &usb_properties,
            windows::Devices::Enumeration::DeviceInformationKind::DeviceInterface,
        )
        .map_err(|error| format!("Could not create USB/WPD device watcher: {error}"))?;

        let changed = on_change.clone();
        usb_watcher
            .Added(&TypedEventHandler::<DeviceWatcher, DeviceInformation>::new(
                move |_, _| {
                    changed();
                    Ok(())
                },
            ))
            .map_err(|error| format!("Could not subscribe to USB/WPD device additions: {error}"))?;
        let changed = on_change.clone();
        usb_watcher
            .Updated(
                &TypedEventHandler::<DeviceWatcher, DeviceInformationUpdate>::new(move |_, _| {
                    changed();
                    Ok(())
                }),
            )
            .map_err(|error| format!("Could not subscribe to USB/WPD device updates: {error}"))?;
        let changed = on_change.clone();
        usb_watcher
            .Removed(
                &TypedEventHandler::<DeviceWatcher, DeviceInformationUpdate>::new(move |_, _| {
                    changed();
                    Ok(())
                }),
            )
            .map_err(|error| format!("Could not subscribe to USB/WPD device removals: {error}"))?;
        usb_watcher
            .Start()
            .map_err(|error| format!("Could not start USB/WPD device watcher: {error}"))?;
        device_watchers.push(usb_watcher);
    }

    let radios = Radio::GetRadiosAsync()
        .map_err(|error| format!("Could not enumerate Bluetooth radios for watching: {error}"))?
        .join()
        .map_err(|error| format!("Could not read Bluetooth radios for watching: {error}"))?;
    let mut radio_watchers = Vec::new();
    for index in 0..radios
        .Size()
        .map_err(|error| format!("Could not read Bluetooth radio count: {error}"))?
    {
        let radio = radios
            .GetAt(index)
            .map_err(|error| format!("Could not read Bluetooth radio: {error}"))?;
        if radio
            .Kind()
            .map_err(|error| format!("Could not read Bluetooth radio kind: {error}"))?
            != RadioKind::Bluetooth
        {
            continue;
        }
        let changed = on_change.clone();
        radio
            .StateChanged(&TypedEventHandler::<Radio, IInspectable>::new(
                move |_, _| {
                    changed();
                    Ok(())
                },
            ))
            .map_err(|error| format!("Could not subscribe to Bluetooth radio changes: {error}"))?;
        radio_watchers.push(radio);
    }

    Ok((device_watchers, radio_watchers))
}

fn read_bluetooth_radio_state() -> Result<Option<bool>, ()> {
    unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.map_err(|_| ())?;
    let _apartment = WinRtApartment;
    let radios = Radio::GetRadiosAsync()
        .map_err(|_| ())?
        .join()
        .map_err(|_| ())?;
    let mut found = false;
    for index in 0..radios.Size().map_err(|_| ())? {
        let radio = radios.GetAt(index).map_err(|_| ())?;
        if radio.Kind().map_err(|_| ())? == RadioKind::Bluetooth {
            found = true;
            match radio.State().map_err(|_| ())? {
                RadioState::On => return Ok(Some(true)),
                RadioState::Off | RadioState::Disabled => return Ok(Some(false)),
                _ => {}
            }
        }
    }
    if found { Err(()) } else { Ok(None) }
}

fn collect_transport(
    selector: HSTRING,
    transport: BluetoothTransport,
    observations: &mut Vec<BluetoothObservation>,
) -> Result<(), String> {
    let requested_properties = vec![
        HSTRING::from("System.Devices.Aep.DeviceAddress"),
        HSTRING::from("System.Devices.Aep.IsConnected"),
        HSTRING::from("System.Devices.Aep.Bluetooth.Cod.Major"),
        HSTRING::from("System.Devices.Aep.Bluetooth.Cod.Minor"),
        HSTRING::from("System.Devices.Aep.Bluetooth.Le.Appearance.Category"),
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
        let category = classify_bluetooth_device(
            property_u16(&properties, "System.Devices.Aep.Bluetooth.Cod.Major"),
            property_u16(&properties, "System.Devices.Aep.Bluetooth.Cod.Minor"),
            property_u16(
                &properties,
                "System.Devices.Aep.Bluetooth.Le.Appearance.Category",
            ),
        );
        let aep_connected = property_bool(&properties, "System.Devices.Aep.IsConnected");
        let (
            direct_connection_state,
            bluetooth_device_connection_status,
            bluetooth_le_device_connection_status,
        ) = match transport {
            BluetoothTransport::BluetoothClassic => {
                let (state, diagnostic) = read_classic_connection_status(&id);
                (state, diagnostic, "not applicable".to_owned())
            }
            BluetoothTransport::BluetoothLowEnergy => {
                let (state, diagnostic) = read_ble_connection_status(&id);
                (state, "not applicable".to_owned(), diagnostic)
            }
        };
        let pnp_connected = bluetooth_address.and_then(read_pnp_connection_state);
        let connection_diagnostics = EndpointConnectionDiagnostics {
            transport,
            bluetooth_device_connection_status,
            bluetooth_le_device_connection_status,
            is_connected: aep_connected,
            pnp_node_connected: pnp_connected,
        };
        let (connection_state, connection_state_reason) =
            resolve_connection_state(direct_connection_state, aep_connected);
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
            category,
            transport,
            paired: true,
            connection_state,
            connection_state_reason,
            connection_diagnostics,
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

fn property_u16(properties: &IMapView<HSTRING, IInspectable>, key: &str) -> Option<u16> {
    let value = properties.Lookup(&HSTRING::from(key)).ok()?;
    value.cast::<IPropertyValue>().ok()?.GetUInt16().ok()
}

fn classify_bluetooth_device(
    cod_major: Option<u16>,
    cod_minor: Option<u16>,
    appearance_category: Option<u16>,
) -> DeviceCategory {
    if let Some(category) = appearance_category {
        match category {
            1 => return DeviceCategory::Phone,
            3 | 4 | 7 | 13 | 14 | 16 | 17 | 18 | 19 => return DeviceCategory::Wearable,
            6 => return DeviceCategory::Controller,
            15 => return DeviceCategory::Input,
            33 | 34 | 49 => return DeviceCategory::Audio,
            _ => {}
        }
    }

    match cod_major {
        Some(2) => DeviceCategory::Phone,
        Some(4) => DeviceCategory::Audio,
        Some(5) => match cod_minor.unwrap_or_default() {
            0x04 | 0x08 | 0x0C | 0x10 | 0x20 | 0x30 => DeviceCategory::Input,
            0x14 | 0x18 | 0x1C | 0x50 | 0x60 | 0x70 => DeviceCategory::Controller,
            _ => DeviceCategory::Other,
        },
        _ => DeviceCategory::Other,
    }
}

fn map_connection_status(status: BluetoothConnectionStatus) -> ConnectionState {
    match status {
        BluetoothConnectionStatus::Connected => ConnectionState::Connected,
        BluetoothConnectionStatus::Disconnected => ConnectionState::Disconnected,
        _ => ConnectionState::Unknown,
    }
}

fn diagnostic_status(status: BluetoothConnectionStatus) -> (Option<ConnectionState>, String) {
    let state = map_connection_status(status);
    (Some(state), format!("{state:?}"))
}

fn read_classic_connection_status(device_id: &HSTRING) -> (Option<ConnectionState>, String) {
    match BluetoothDevice::FromIdAsync(device_id).and_then(|op| op.join()) {
        Ok(device) => match device.ConnectionStatus() {
            Ok(status) => diagnostic_status(status),
            Err(error) => (
                None,
                format!("unavailable (HRESULT 0x{:08X})", error.code().0 as u32),
            ),
        },
        Err(error) => (
            None,
            format!("unavailable (HRESULT 0x{:08X})", error.code().0 as u32),
        ),
    }
}

fn read_ble_connection_status(device_id: &HSTRING) -> (Option<ConnectionState>, String) {
    match BluetoothLEDevice::FromIdAsync(device_id).and_then(|op| op.join()) {
        Ok(device) => match device.ConnectionStatus() {
            Ok(status) => diagnostic_status(status),
            Err(error) => (
                None,
                format!("unavailable (HRESULT 0x{:08X})", error.code().0 as u32),
            ),
        },
        Err(error) => (
            None,
            format!("unavailable (HRESULT 0x{:08X})", error.code().0 as u32),
        ),
    }
}

fn resolve_connection_state(
    direct_status: Option<ConnectionState>,
    aep_connected: Option<bool>,
) -> (ConnectionState, Option<String>) {
    match direct_status {
        Some(ConnectionState::Connected) if aep_connected == Some(true) => {
            return (ConnectionState::Connected, None);
        }
        Some(ConnectionState::Disconnected) => return (ConnectionState::Disconnected, None),
        Some(ConnectionState::Connected) => {
            return (
                ConnectionState::Unknown,
                Some("Bluetooth reported Connected without current AEP confirmation".into()),
            );
        }
        Some(ConnectionState::Unknown) => {
            return (
                ConnectionState::Unknown,
                Some("Windows Bluetooth connection status is unknown".into()),
            );
        }
        // Some Classic AEP IDs cannot be materialized as BluetoothDevice objects.
        // The IsConnected property was read on the current DeviceInformation result;
        // use that fresh value when the transport API has no status.
        None => match aep_connected {
            Some(true) => return (ConnectionState::Connected, None),
            Some(false) => return (ConnectionState::Disconnected, None),
            None => {}
        },
    }
    match aep_connected {
        Some(false) => (ConnectionState::Disconnected, None),
        Some(true) => (
            ConnectionState::Unknown,
            Some("AEP IsConnected could not be read".into()),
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
            resolve_connection_state(None, Some(false)).0,
            ConnectionState::Disconnected
        );
    }

    #[test]
    fn conflicting_live_sources_report_unknown() {
        let (state, reason) =
            resolve_connection_state(Some(ConnectionState::Connected), Some(false));
        assert_eq!(state, ConnectionState::Unknown);
        assert!(reason.is_some());
    }

    #[test]
    fn current_aep_connected_value_is_used_when_transport_api_has_no_object() {
        assert_eq!(
            resolve_connection_state(None, Some(true)).0,
            ConnectionState::Connected
        );
    }

    #[test]
    fn disconnected_aep_never_lets_a_stale_endpoint_remain_connected() {
        assert_eq!(
            resolve_connection_state(Some(ConnectionState::Connected), Some(false)).0,
            ConnectionState::Unknown
        );
    }

    #[test]
    fn related_pnp_node_matches_by_bluetooth_address() {
        assert!(pnp_instance_id_matches_address(
            r"BTHENUM\{0000111E-0000-1000-8000-00805F9B34FB}\8&12345678&0&A1B2C3D4E5F6_C00000000",
            0xA1B2C3D4E5F6,
        ));
        assert!(!pnp_instance_id_matches_address(
            r"BTHENUM\Dev_112233445566\8&12345678&0&BluetoothDevice_112233445566",
            0xA1B2C3D4E5F6,
        ));
    }

    #[test]
    fn bluetooth_categories_use_windows_reported_class_metadata() {
        assert_eq!(
            classify_bluetooth_device(Some(4), Some(0), None),
            DeviceCategory::Audio
        );
        assert_eq!(
            classify_bluetooth_device(None, None, Some(3)),
            DeviceCategory::Wearable
        );
        assert_eq!(
            classify_bluetooth_device(Some(5), Some(0x10), None),
            DeviceCategory::Input
        );
        assert_eq!(
            classify_bluetooth_device(None, None, Some(99)),
            DeviceCategory::Other
        );
    }
}
