use serde::Serialize;
use std::collections::HashMap;

#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize)]
#[serde(transparent)]
pub struct DeviceId(pub String);

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum BluetoothTransport {
    BluetoothClassic,
    BluetoothLowEnergy,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ConnectionState {
    Connected,
    Disconnected,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum DeviceCategory {
    Mobile,
    Wearable,
    Audio,
    Input,
    Controller,
    Other,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub id: DeviceId,
    pub name: String,
    pub category: DeviceCategory,
    pub transports: Vec<BluetoothTransport>,
    pub paired: bool,
    pub connection_state: ConnectionState,
    pub connection_state_reason: Option<String>,
    pub is_selected: bool,
}

/// A single transport-specific observation returned by the Windows Bluetooth API.
#[derive(Clone, Debug)]
pub struct BluetoothObservation {
    /// Stable Windows device interface ID for this transport endpoint.
    pub platform_id: String,
    /// Bluetooth address, when Windows exposes it. Shared addresses let dual-mode
    /// Classic/BLE endpoints collapse to one logical device without using names.
    pub bluetooth_address: Option<u64>,
    pub name: String,
    pub transport: BluetoothTransport,
    pub paired: bool,
    pub connection_state: ConnectionState,
    pub connection_state_reason: Option<String>,
}

/// Boundary around native Windows APIs so domain logic can be tested with fakes.
pub trait BluetoothPlatform: Send + Sync {
    fn enumerate_paired_devices(&self) -> Result<Vec<BluetoothObservation>, String>;
}

#[derive(Default)]
pub struct DeviceRegistry {
    devices: Vec<Device>,
}

impl DeviceRegistry {
    pub fn from_platform(platform: &impl BluetoothPlatform) -> Result<Self, String> {
        let observations = platform.enumerate_paired_devices()?;
        Ok(Self::from_observations(observations))
    }

    pub fn from_observations(observations: Vec<BluetoothObservation>) -> Self {
        let mut devices: HashMap<DeviceId, Device> = HashMap::new();

        for observation in observations {
            let id = stable_device_id(&observation);
            match devices.get_mut(&id) {
                Some(device) => {
                    if !device.transports.contains(&observation.transport) {
                        device.transports.push(observation.transport);
                    }
                    device.paired |= observation.paired;
                    device.connection_state = merge_connection_state(
                        device.connection_state,
                        observation.connection_state,
                    );
                    if device.connection_state == ConnectionState::Unknown
                        && device.connection_state_reason.is_none()
                    {
                        device.connection_state_reason = observation.connection_state_reason;
                    }
                }
                None => {
                    devices.insert(
                        id.clone(),
                        Device {
                            id,
                            name: observation.name,
                            category: DeviceCategory::Other,
                            transports: vec![observation.transport],
                            paired: observation.paired,
                            connection_state: observation.connection_state,
                            connection_state_reason: observation.connection_state_reason,
                            is_selected: false,
                        },
                    );
                }
            }
        }

        let mut devices: Vec<_> = devices.into_values().collect();
        devices.sort_by(|left, right| left.id.0.cmp(&right.id.0));
        Self { devices }
    }

    pub fn devices(&self) -> &[Device] {
        &self.devices
    }

    /// Dashboard selection logic is kept pure so it can be tested before the
    /// persistent selection UI and SQLite store are added in later milestones.
    pub fn selected_connected(&self) -> Vec<&Device> {
        self.devices
            .iter()
            .filter(|device| {
                device.is_selected && device.connection_state == ConnectionState::Connected
            })
            .collect()
    }
}

fn stable_device_id(observation: &BluetoothObservation) -> DeviceId {
    match observation
        .bluetooth_address
        .filter(|address| *address != 0)
    {
        Some(address) => DeviceId(format!("bluetooth-address:{address:012X}")),
        None => DeviceId(observation.platform_id.clone()),
    }
}

fn merge_connection_state(left: ConnectionState, right: ConnectionState) -> ConnectionState {
    match (left, right) {
        (ConnectionState::Connected, _) | (_, ConnectionState::Connected) => {
            ConnectionState::Connected
        }
        (ConnectionState::Unknown, _) | (_, ConnectionState::Unknown) => ConnectionState::Unknown,
        _ => ConnectionState::Disconnected,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeBluetoothPlatform {
        observations: Vec<BluetoothObservation>,
    }

    impl BluetoothPlatform for FakeBluetoothPlatform {
        fn enumerate_paired_devices(&self) -> Result<Vec<BluetoothObservation>, String> {
            Ok(self.observations.clone())
        }
    }

    fn observation(
        platform_id: &str,
        address: Option<u64>,
        name: &str,
        transport: BluetoothTransport,
        connection_state: ConnectionState,
    ) -> BluetoothObservation {
        BluetoothObservation {
            platform_id: platform_id.to_owned(),
            bluetooth_address: address,
            name: name.to_owned(),
            transport,
            paired: true,
            connection_state,
            connection_state_reason: None,
        }
    }

    #[test]
    fn merges_dual_mode_endpoints_by_bluetooth_identity() {
        let platform = FakeBluetoothPlatform {
            observations: vec![
                observation(
                    "classic-endpoint",
                    Some(0xAABBCCDDEEFF),
                    "Headset",
                    BluetoothTransport::BluetoothClassic,
                    ConnectionState::Disconnected,
                ),
                observation(
                    "ble-endpoint",
                    Some(0xAABBCCDDEEFF),
                    "Headset BLE",
                    BluetoothTransport::BluetoothLowEnergy,
                    ConnectionState::Connected,
                ),
            ],
        };

        let registry = DeviceRegistry::from_platform(&platform).unwrap();
        assert_eq!(registry.devices().len(), 1);
        let device = &registry.devices()[0];
        assert_eq!(device.id.0, "bluetooth-address:AABBCCDDEEFF");
        assert_eq!(device.transports.len(), 2);
        assert_eq!(device.connection_state, ConnectionState::Connected);
    }

    #[test]
    fn keeps_distinct_same_name_devices_separate_by_stable_id() {
        let registry = DeviceRegistry::from_observations(vec![
            observation(
                "endpoint-one",
                None,
                "Speaker",
                BluetoothTransport::BluetoothClassic,
                ConnectionState::Connected,
            ),
            observation(
                "endpoint-two",
                None,
                "Speaker",
                BluetoothTransport::BluetoothClassic,
                ConnectionState::Disconnected,
            ),
        ]);

        assert_eq!(registry.devices().len(), 2);
        assert_ne!(registry.devices()[0].id, registry.devices()[1].id);
    }

    #[test]
    fn paired_does_not_mean_connected_in_dashboard_selection() {
        let mut registry = DeviceRegistry::from_observations(vec![
            observation(
                "connected",
                None,
                "Connected",
                BluetoothTransport::BluetoothClassic,
                ConnectionState::Connected,
            ),
            observation(
                "paired",
                None,
                "Paired",
                BluetoothTransport::BluetoothLowEnergy,
                ConnectionState::Disconnected,
            ),
        ]);
        registry.devices[0].is_selected = true;
        registry.devices[1].is_selected = true;

        let selected_connected = registry.selected_connected();
        assert_eq!(selected_connected.len(), 1);
        assert_eq!(selected_connected[0].name, "Connected");
        assert!(registry.devices().iter().all(|device| device.paired));
    }

    #[test]
    fn preserves_unknown_connection_status() {
        let registry = DeviceRegistry::from_observations(vec![observation(
            "unknown",
            None,
            "Device",
            BluetoothTransport::BluetoothLowEnergy,
            ConnectionState::Unknown,
        )]);
        assert_eq!(
            registry.devices()[0].connection_state,
            ConnectionState::Unknown
        );
        assert!(registry.selected_connected().is_empty());
    }
}
