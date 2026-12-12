use crate::devices::{DeviceCategory, UsbObservation, UsbPlatform};
use windows::Devices::Enumeration::{DeviceInformation, DeviceInformationKind};
use windows::Foundation::IPropertyValue;
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize};
use windows::core::{GUID, HSTRING, IInspectable, Interface};
use windows_collections::{IIterable, IMapView};

pub const USB_DEVICE_SELECTORS: [&str; 2] = [
    "System.Devices.InterfaceClassGuid:=\"{A5DCBF10-6530-11D2-901F-00C04FB951ED}\"",
    "System.Devices.InterfaceClassGuid:=\"{6AC27878-A6FA-4155-BA85-F98F491D4F33}\"",
];

const USB_INTERFACE_PROPERTIES: &[&str] = &[
    "System.Devices.ContainerId",
    "System.Devices.DeviceInstanceId",
    "System.Devices.InterfaceEnabled",
];
const USB_DEVICE_PROPERTIES: &[&str] = &["System.Devices.InLocalMachineContainer"];
const USB_CONTAINER_PROPERTIES: &[&str] = &[
    "System.Devices.LocalMachine",
    "System.Devices.Connected",
    "System.Devices.CategoryIds",
];

pub struct WindowsUsbPlatform;

struct WinRtApartment;

impl Drop for WinRtApartment {
    fn drop(&mut self) {
        unsafe { RoUninitialize() };
    }
}

impl UsbPlatform for WindowsUsbPlatform {
    fn enumerate_usb_devices(&self) -> Result<Vec<UsbObservation>, String> {
        unsafe { RoInitialize(RO_INIT_MULTITHREADED) }
            .map_err(|error| format!("Windows Runtime initialization failed: {error}"))?;
        let _apartment = WinRtApartment;

        let properties: IIterable<HSTRING> = USB_INTERFACE_PROPERTIES
            .iter()
            .map(|property| HSTRING::from(*property))
            .collect::<Vec<_>>()
            .into();
        let container_properties: IIterable<HSTRING> = USB_CONTAINER_PROPERTIES
            .iter()
            .map(|property| HSTRING::from(*property))
            .collect::<Vec<_>>()
            .into();
        let device_properties: IIterable<HSTRING> = USB_DEVICE_PROPERTIES
            .iter()
            .map(|property| HSTRING::from(*property))
            .collect::<Vec<_>>()
            .into();
        let mut observations = Vec::new();
        for selector in USB_DEVICE_SELECTORS {
            let selector = HSTRING::from(selector);
            let interfaces =
                DeviceInformation::FindAllAsyncWithKindAqsFilterAndAdditionalProperties(
                    &selector,
                    &properties,
                    DeviceInformationKind::DeviceInterface,
                )
                .map_err(|error| format!("Could not start USB/WPD enumeration: {error}"))?
                .join()
                .map_err(|error| format!("Could not finish USB/WPD enumeration: {error}"))?;

            for index in 0..interfaces
                .Size()
                .map_err(|error| format!("Could not read USB/WPD device count: {error}"))?
            {
                let interface = interfaces
                    .GetAt(index)
                    .map_err(|error| format!("Could not read USB interface {index}: {error}"))?;
                let interface_properties = interface
                    .Properties()
                    .map_err(|error| format!("Could not read USB interface properties: {error}"))?;
                if property_bool(&interface_properties, "System.Devices.InterfaceEnabled")
                    != Some(true)
                {
                    continue;
                }
                let Some(container_id) =
                    property_guid(&interface_properties, "System.Devices.ContainerId")
                else {
                    continue;
                };
                let container_device_id = HSTRING::from(format!("{container_id:?}"));
                let Ok(container) =
                    DeviceInformation::CreateFromIdAsyncWithKindAndAdditionalProperties(
                        &container_device_id,
                        &container_properties,
                        DeviceInformationKind::DeviceContainer,
                    )
                    .and_then(|operation| operation.join())
                else {
                    continue;
                };
                let container_props = match container.Properties() {
                    Ok(properties) => properties,
                    Err(_) => continue,
                };
                let connected = property_bool(&container_props, "System.Devices.Connected");
                let Some(instance_id) =
                    property_string(&interface_properties, "System.Devices.DeviceInstanceId")
                else {
                    continue;
                };
                let device_id = HSTRING::from(&instance_id);
                let Ok(device) =
                    DeviceInformation::CreateFromIdAsyncWithKindAndAdditionalProperties(
                        &device_id,
                        &device_properties,
                        DeviceInformationKind::Device,
                    )
                    .and_then(|operation| operation.join())
                else {
                    continue;
                };
                let device_props = match device.Properties() {
                    Ok(properties) => properties,
                    Err(_) => continue,
                };
                let external = is_external_device(
                    property_bool(&device_props, "System.Devices.InLocalMachineContainer"),
                    property_bool(&container_props, "System.Devices.LocalMachine"),
                );
                let categories =
                    property_string_array(&container_props, "System.Devices.CategoryIds")
                        .unwrap_or_default();
                let name = device
                    .Name()
                    .map_err(|error| format!("Could not read USB/WPD device name: {error}"))?
                    .to_string();

                observations.push(UsbObservation {
                    id: format!("usb-container:{container_id:?}"),
                    name,
                    category: classify_windows_category_ids(&categories),
                    connected: connected == Some(true),
                    external,
                    hub_or_controller: is_hub_or_controller(&instance_id, &categories),
                });
            }
        }
        Ok(observations)
    }
}

fn property_value(
    properties: &IMapView<HSTRING, IInspectable>,
    key: &str,
) -> Option<IPropertyValue> {
    properties.Lookup(&HSTRING::from(key)).ok()?.cast().ok()
}

fn property_bool(properties: &IMapView<HSTRING, IInspectable>, key: &str) -> Option<bool> {
    property_value(properties, key)?.GetBoolean().ok()
}

fn property_guid(properties: &IMapView<HSTRING, IInspectable>, key: &str) -> Option<GUID> {
    property_value(properties, key)?.GetGuid().ok()
}

fn property_string(properties: &IMapView<HSTRING, IInspectable>, key: &str) -> Option<String> {
    property_value(properties, key)?
        .GetString()
        .ok()
        .map(|value| value.to_string())
}

fn property_string_array(
    properties: &IMapView<HSTRING, IInspectable>,
    key: &str,
) -> Option<Vec<String>> {
    let property = property_value(properties, key)?;
    let mut values = windows::core::Array::<HSTRING>::default();
    property.GetStringArray(&mut values).ok()?;
    Some(values.iter().map(|value| value.to_string()).collect())
}

pub fn classify_windows_category_ids(category_ids: &[String]) -> DeviceCategory {
    for category in category_ids.iter().map(|value| value.to_ascii_lowercase()) {
        if category.starts_with("audio.") {
            return DeviceCategory::Audio;
        }
        if category.contains("input.gaming") || category.contains("controller") {
            return DeviceCategory::Controller;
        }
        if category.starts_with("input.") {
            return DeviceCategory::Input;
        }
        if category.starts_with("phone.") || category == "phone" {
            return DeviceCategory::Phone;
        }
        if category.starts_with("wearable.") || category == "wearable" {
            return DeviceCategory::Wearable;
        }
        if category.starts_with("storage.") || category == "storage" {
            return DeviceCategory::Storage;
        }
    }
    DeviceCategory::Other
}

fn is_hub_or_controller(instance_id: &str, category_ids: &[String]) -> bool {
    let instance_id = instance_id.to_ascii_uppercase();
    instance_id.starts_with("USB\\ROOT_HUB")
        || instance_id.starts_with("USB\\ROOT_HUB30")
        || category_ids.iter().any(|category| {
            let category = category.to_ascii_lowercase();
            category.contains("usb.hub") || category.contains("usb.hostcontroller")
        })
}

fn is_external_device(
    in_local_machine_container: Option<bool>,
    container_is_local_machine: Option<bool>,
) -> bool {
    in_local_machine_container == Some(false) && container_is_local_machine == Some(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_windows_category_ids_and_falls_back_to_other() {
        assert_eq!(
            classify_windows_category_ids(&["Audio.Headphone".into()]),
            DeviceCategory::Audio
        );
        assert_eq!(
            classify_windows_category_ids(&["Input.Gaming".into()]),
            DeviceCategory::Controller
        );
        assert_eq!(
            classify_windows_category_ids(&["Phone".into()]),
            DeviceCategory::Phone
        );
        assert_eq!(
            classify_windows_category_ids(&["Storage.Removable".into()]),
            DeviceCategory::Storage
        );
        assert_eq!(
            classify_windows_category_ids(&["Unknown.Type".into()]),
            DeviceCategory::Other
        );
    }

    #[test]
    fn hides_windows_reported_hubs_and_host_controllers() {
        assert!(is_hub_or_controller(r"USB\ROOT_HUB30\4&123", &[]));
        assert!(is_hub_or_controller("usb\\device", &["USB.Hub".into()]));
        assert!(!is_hub_or_controller("USB\\VID_1234&PID_5678", &[]));
    }

    #[test]
    fn only_includes_devices_windows_reports_as_external() {
        assert!(is_external_device(Some(false), Some(false)));
        assert!(!is_external_device(Some(true), Some(true)));
        assert!(!is_external_device(None, Some(false)));
        assert!(!is_external_device(Some(false), None));
    }

    #[test]
    fn enumerates_generic_usb_and_windows_portable_device_interfaces() {
        assert!(USB_DEVICE_SELECTORS[0].contains("A5DCBF10-6530-11D2-901F-00C04FB951ED"));
        assert!(USB_DEVICE_SELECTORS[1].contains("6AC27878-A6FA-4155-BA85-F98F491D4F33"));
    }
}
