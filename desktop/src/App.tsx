import { useCallback, useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { displayDeviceName } from "./lib/deviceLabel";
import { groupConnectedDevices, tabEmptyMessage, type BluetoothState, type DashboardTab, type DeviceCategory } from "./lib/dashboard";
import "./App.css";

type Device = {
  id: string;
  name: string;
  category: DeviceCategory;
  connectionType: "bluetooth" | "usb";
  transports: ("bluetoothClassic" | "bluetoothLowEnergy")[];
  paired: boolean;
  connectionState: "connected" | "disconnected" | "unknown";
  connectionStateReason: string | null;
  batteryPercent: number | null;
};

type DeviceListResponse = {
  devices: Device[];
  usbDevices: Device[];
  adapterState: BluetoothState;
};

const TABS: { id: DashboardTab; label: string }[] = [
  { id: "bluetooth", label: "Bluetooth" },
  { id: "wifi", label: "Wi-Fi" },
  { id: "usb", label: "USB" },
];

function categoryLabel(category: DeviceCategory): string {
  switch (category) {
    case "phone": return "Phones";
    case "wearable": return "Wearables";
    case "audio": return "Audio";
    case "input": return "Input";
    case "controller": return "Controllers";
    case "storage": return "Storage";
    default: return "Other";
  }
}

function transportLabel(device: Device): string {
  if (device.connectionType === "usb") return "USB";
  return device.transports.map((transport) => transport === "bluetoothClassic" ? "Bluetooth Classic" : "Bluetooth LE").join(" · ") || "Bluetooth";
}

function TabIcon({ tab }: { tab: DashboardTab }) {
  if (tab === "wifi") {
    return <svg viewBox="0 0 32 32" aria-hidden="true"><path d="M3.5 11.5a19 19 0 0 1 25 0M7.5 16a13 13 0 0 1 17 0M11.5 20.5a7 7 0 0 1 9 0M16 25.5h.01" /></svg>;
  }
  if (tab === "usb") {
    return <svg viewBox="0 0 32 32" aria-hidden="true"><path d="M16 4v17m0-17-3 3m3-3 3 3M16 14l-5-5m5 5 5-5M16 21l-5 5m5-5 5 5M11 26H7v-4m14 4h4v-4M11 9H8V6m13 3h3V6" /></svg>;
  }
  return <svg viewBox="0 0 32 32" aria-hidden="true"><path d="M16 3v26l8-7-8-6 8-6-8-7ZM8 10l16 12M8 22l16-12" /></svg>;
}

export default function App() {
  const [activeTab, setActiveTab] = useState<DashboardTab>("bluetooth");
  const [devices, setDevices] = useState<Device[]>([]);
  const [usbDevices, setUsbDevices] = useState<Device[]>([]);
  const [bluetoothState, setBluetoothState] = useState<BluetoothState>("unavailable");
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refreshDevices = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const result = await invoke<DeviceListResponse>("list_devices");
      setDevices(result.devices);
      setUsbDevices(result.usbDevices);
      setBluetoothState(result.adapterState);
    } catch (cause) {
      setError(typeof cause === "string" ? cause : "Device enumeration failed. Check Windows device settings and retry.");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => { void refreshDevices(); }, [refreshDevices]);
  useEffect(() => {
    let cancelled = false;
    let unlisten: (() => void) | undefined;
    let debounce: ReturnType<typeof setTimeout> | undefined;

    void listen("devices-updated", () => {
      if (debounce) clearTimeout(debounce);
      debounce = setTimeout(() => { void refreshDevices(); }, 250);
    }).then((stopListening) => {
      if (cancelled) stopListening();
      else unlisten = stopListening;
    });
    void invoke("start_device_watchers").catch((cause) => {
      console.error("Could not start device watchers", cause);
    });

    return () => {
      cancelled = true;
      if (debounce) clearTimeout(debounce);
      unlisten?.();
    };
  }, [refreshDevices]);

  const currentDevices = activeTab === "bluetooth"
    ? (bluetoothState === "on" ? devices : [])
    : activeTab === "usb" ? usbDevices : [];
  const groups = useMemo(() => groupConnectedDevices(currentDevices), [currentDevices]);
  const deviceCount = groups.reduce((total, group) => total + group.devices.length, 0);
  const emptyMessage = tabEmptyMessage(activeTab, bluetoothState);

  const openBluetoothSettings = async () => {
    try {
      await openUrl("ms-settings:bluetooth");
    } catch {
      setError("Could not open Windows Bluetooth settings.");
    }
  };

  return (
    <main className="app-shell">
      <header className="topbar">
        <a className="brand" href="#home" aria-label="HubDeck home">
          <span className="brand-mark" aria-hidden="true"><span /></span>
          <span>Hub<span>Deck</span></span>
        </a>
        <div className="topbar-actions">
          <span className="platform-label"><span className="platform-dot" /> Windows desktop</span>
        </div>
      </header>

      <section className="hero" id="home">
        <div>
          <p className="eyebrow">YOUR CONNECTED SETUP</p>
          <h1>Connected devices</h1>
          <p className="hero-copy">A live view of devices connected to this PC right now.</p>
        </div>
        <button className="refresh-button" type="button" onClick={() => void refreshDevices()} disabled={loading}>
          <svg viewBox="0 0 20 20" aria-hidden="true"><path d="M16.2 7.4A6.5 6.5 0 0 0 4.7 5.5L3 7.2M3.2 3.8v3.5h3.5M3.8 12.6a6.5 6.5 0 0 0 11.5 1.9l1.7-1.7m-.2 3.4v-3.5h-3.5" /></svg>
          {loading ? "Refreshing" : "Refresh devices"}
        </button>
      </section>

      <div className="connection-tabs" role="tablist" aria-label="Connection type">
        {TABS.map((tab) => (
          <button
            key={tab.id}
            id={`tab-${tab.id}`}
            type="button"
            role="tab"
            aria-selected={activeTab === tab.id}
            aria-controls="device-tab-panel"
            className="connection-tab"
            onClick={() => setActiveTab(tab.id)}
          >
            <TabIcon tab={tab.id} />
            {tab.label}
          </button>
        ))}
      </div>

      <section className="device-panel" id="device-tab-panel" role="tabpanel" aria-labelledby={`tab-${activeTab}`}>
        <div className="panel-heading">
          <div>
            <span className="section-kicker">LIVE CONNECTIONS</span>
            <h2 id="device-panel-title">{TABS.find((tab) => tab.id === activeTab)?.label} devices</h2>
          </div>
          <div className="device-count" aria-label={`${deviceCount} connected devices`}>
            <span className={`count-dot${deviceCount === 0 ? " is-idle" : ""}`} />{deviceCount}<span className="count-caption">connected</span>
          </div>
        </div>

        {loading && <div className="empty-state" role="status"><span className="loading-ring" /><p>Checking your devices…</p></div>}
        {error && <div className="error-state" role="alert"><span className="state-icon">!</span><div><strong>Couldn’t refresh devices</strong><p>{error}</p></div></div>}
        {!loading && !error && groups.length === 0 && (
          <div className="empty-state">
            <div className="empty-icon"><TabIcon tab={activeTab} /></div>
            <h3>{emptyMessage}</h3>
            {activeTab === "bluetooth" && bluetoothState === "off" ? (
              <>
                <p>Turn on Bluetooth in Windows to see connected devices.</p>
                <button className="empty-action" type="button" onClick={() => void openBluetoothSettings()}>Open Bluetooth Settings</button>
              </>
            ) : activeTab === "wifi" ? (
              <p>Wi-Fi devices will appear here when a supported HubDeck phone companion is connected.</p>
            ) : activeTab === "usb" ? (
              <p>Connect an external USB device to see it here.</p>
            ) : bluetoothState === "on" ? (
              <p>Connect a Bluetooth device to your PC to see it here.</p>
            ) : (
              <p>Check your Windows Bluetooth adapter and device settings.</p>
            )}
          </div>
        )}
        {!loading && !error && groups.length > 0 && (
          <div className="category-list">
            {groups.map((group) => (
              <section className="category-section" key={group.category} aria-labelledby={`category-${activeTab}-${group.category}`}>
                <div className="category-heading">
                  <h3 id={`category-${activeTab}-${group.category}`}>{group.title}</h3>
                  <span>{group.devices.length}</span>
                </div>
                <ul className="device-list dashboard-device-list">
                  {group.devices.map((device) => (
                    <li className="device-card dashboard-device-card" key={device.id}>
                      <div className="device-icon" aria-hidden="true"><TabIcon tab={device.connectionType === "usb" ? "usb" : "bluetooth"} /></div>
                      <div className="device-info">
                        <h3>{displayDeviceName(device.name)}</h3>
                        <p>{categoryLabel(device.category)} · {transportLabel(device)}</p>
                      </div>
                      <span className="connected-badge"><span />Connected</span>
                      {device.batteryPercent !== null && (
                        <div className={`battery-value${device.batteryPercent <= 20 ? " is-low" : ""}`} role="img" aria-label={`Battery ${device.batteryPercent}%`}>
                          <svg viewBox="0 0 24 24" aria-hidden="true">
                            <path d="M4 7.5h15a1.5 1.5 0 0 1 1.5 1.5v6a1.5 1.5 0 0 1-1.5 1.5H4A1.5 1.5 0 0 1 2.5 15V9A1.5 1.5 0 0 1 4 7.5ZM22 10v4" />
                            <rect className="battery-fill" x="4.5" y="9.5" width={Math.min(14, device.batteryPercent * 0.14)} height="5" rx="0.8" />
                          </svg>
                          <span>{device.batteryPercent}%</span>
                        </div>
                      )}
                    </li>
                  ))}
                </ul>
              </section>
            ))}
          </div>
        )}
        {!loading && !error && <div className="panel-footer"><span className="secure-mark">✓</span> Only devices connected right now are shown.</div>}
      </section>

      <footer className="app-footer"><span>HubDeck</span><span>Windows foundation</span></footer>
    </main>
  );
}
