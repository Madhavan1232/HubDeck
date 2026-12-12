export type DeviceCategory = "phone" | "wearable" | "audio" | "input" | "controller" | "storage" | "other";

export type ConnectedCandidate = {
  category: DeviceCategory;
  connectionState: "connected" | "disconnected" | "unknown";
};

export type DeviceGroup<T extends ConnectedCandidate> = {
  category: DeviceCategory;
  title: string;
  devices: T[];
};

export type DashboardTab = "bluetooth" | "wifi" | "usb";
export type BluetoothState = "on" | "off" | "noAdapter" | "unavailable";

const CATEGORY_ORDER: { category: DeviceCategory; title: string }[] = [
  { category: "audio", title: "Audio" },
  { category: "input", title: "Input" },
  { category: "phone", title: "Phones" },
  { category: "wearable", title: "Wearables" },
  { category: "controller", title: "Controllers" },
  { category: "storage", title: "Storage" },
  { category: "other", title: "Other" },
];

export function groupConnectedDevices<T extends ConnectedCandidate>(devices: T[]): DeviceGroup<T>[] {
  const connected = devices.filter((device) => device.connectionState === "connected");
  return CATEGORY_ORDER.flatMap(({ category, title }) => {
    const groupDevices = connected.filter((device) => device.category === category);
    return groupDevices.length > 0 ? [{ category, title, devices: groupDevices }] : [];
  });
}

export function tabEmptyMessage(tab: DashboardTab, bluetoothState: BluetoothState): string {
  if (tab === "wifi") return "No Wi-Fi devices connected";
  if (tab === "usb") return "No USB devices connected";
  switch (bluetoothState) {
    case "off": return "Bluetooth is turned off";
    case "noAdapter": return "No Bluetooth adapter found";
    case "unavailable": return "Bluetooth status unavailable";
    default: return "No Bluetooth devices connected";
  }
}
