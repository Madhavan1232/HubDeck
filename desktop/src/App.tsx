import { useCallback, useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { displayDeviceName } from "./lib/deviceLabel";
import { groupDashboardDevices, type DeviceCategory } from "./lib/dashboard";
import "./App.css";

type Device = {
  id: string;
  name: string;
  category: DeviceCategory;
  transports: ("bluetoothClassic" | "bluetoothLowEnergy")[];
  paired: boolean;
  connectionState: "connected" | "disconnected" | "unknown";
  connectionStateReason: string | null;
  batteryPercent: number | null;
  isSelected: boolean;
};

type DeviceListResponse = {
  devices: Device[];
  newDeviceIds: string[];
  adapterState: "on" | "off" | "noAdapter" | "unavailable";
  emptyMessage: string;
};

function transportLabel(transports: Device["transports"]): string {
  return transports.map((transport) => transport === "bluetoothClassic" ? "Bluetooth Classic" : "Bluetooth LE").join(" · ");
}

export default function App() {
  const [activeView, setActiveView] = useState<"dashboard" | "manage">("dashboard");
  const [devices, setDevices] = useState<Device[]>([]);
  const [newDeviceIds, setNewDeviceIds] = useState<Set<string>>(() => new Set());
  const [updatingSelections, setUpdatingSelections] = useState<Set<string>>(() => new Set());
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [emptyMessage, setEmptyMessage] = useState("No connected devices");
  const dashboardGroups = useMemo(() => groupDashboardDevices(devices), [devices]);
  const dashboardDeviceCount = dashboardGroups.reduce((count, group) => count + group.devices.length, 0);

  const refreshDevices = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const result = await invoke<DeviceListResponse>("list_bluetooth_devices");
      setDevices(result.devices);
      setNewDeviceIds((previous) => new Set([...previous, ...result.newDeviceIds]));
      setEmptyMessage(result.emptyMessage);
    } catch (cause) {
      setError(typeof cause === "string" ? cause : "Bluetooth enumeration failed. Check Windows Bluetooth settings and retry.");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => { void refreshDevices(); }, [refreshDevices]);
  useEffect(() => {
    let cancelled = false;
    let unlisten: (() => void) | undefined;
    let debounce: ReturnType<typeof setTimeout> | undefined;

    void listen("bluetooth-devices-updated", () => {
      if (debounce) clearTimeout(debounce);
      debounce = setTimeout(() => { void refreshDevices(); }, 250);
    }).then((stopListening) => {
      if (cancelled) stopListening();
      else unlisten = stopListening;
    });
    void invoke("start_bluetooth_watchers").catch((cause) => {
      console.error("Could not start Bluetooth watchers", cause);
    });

    return () => {
      cancelled = true;
      if (debounce) clearTimeout(debounce);
      unlisten?.();
    };
  }, [refreshDevices]);

  const updateSelection = async (device: Device, isSelected: boolean) => {
    setUpdatingSelections((previous) => new Set(previous).add(device.id));
    try {
      await invoke("set_device_selected", { deviceId: device.id, isSelected });
      setDevices((previous) => previous.map((entry) => entry.id === device.id ? { ...entry, isSelected } : entry));
    } catch (cause) {
      setError(typeof cause === "string" ? cause : "Could not save this device selection.");
    } finally {
      setUpdatingSelections((previous) => {
        const next = new Set(previous);
        next.delete(device.id);
        return next;
      });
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
          <nav className="primary-nav" aria-label="Primary navigation">
            <button type="button" className="nav-link" aria-current={activeView === "dashboard" ? "page" : undefined} onClick={() => setActiveView("dashboard")}>Dashboard</button>
            <button type="button" className="nav-link" aria-current={activeView === "manage" ? "page" : undefined} onClick={() => setActiveView("manage")}>Manage devices</button>
          </nav>
          <span className="platform-label"><span className="platform-dot" /> Windows desktop</span>
        </div>
      </header>

      <section className="hero" id="home">
        <div>
          <p className="eyebrow">{activeView === "dashboard" ? "YOUR CONNECTED SETUP" : "YOUR DEVICE LIBRARY"}</p>
          <h1>{activeView === "dashboard" ? "Dashboard" : "Manage devices"}</h1>
          <p className="hero-copy">{activeView === "dashboard" ? "A live view of the devices you selected." : "Choose which connected devices will appear on your dashboard."}</p>
        </div>
        <button className="refresh-button" type="button" onClick={() => void refreshDevices()} disabled={loading}>
          <svg viewBox="0 0 20 20" aria-hidden="true"><path d="M16.2 7.4A6.5 6.5 0 0 0 4.7 5.5L3 7.2M3.2 3.8v3.5h3.5M3.8 12.6a6.5 6.5 0 0 0 11.5 1.9l1.7-1.7m-.2 3.4v-3.5h-3.5" /></svg>
          {loading ? "Refreshing" : "Refresh devices"}
        </button>
      </section>

      <section className="device-panel" aria-labelledby="device-panel-title">
        <div className="panel-heading">
          <div>
            <span className="section-kicker">{activeView === "dashboard" ? "SELECTED · CONNECTED" : "CONNECTED RIGHT NOW"}</span>
            <h2 id="device-panel-title">{activeView === "dashboard" ? "Dashboard devices" : "Your devices"}</h2>
          </div>
          <div className="device-count" aria-label={`${activeView === "dashboard" ? dashboardDeviceCount : devices.length} ${activeView === "dashboard" ? "dashboard devices" : "connected devices"}`}>
            <span className={`count-dot${(activeView === "dashboard" ? dashboardDeviceCount : devices.length) === 0 ? " is-idle" : ""}`} />{activeView === "dashboard" ? dashboardDeviceCount : devices.length}<span className="count-caption">{activeView === "dashboard" ? "on dashboard" : "connected"}</span>
          </div>
        </div>

        {loading && <div className="empty-state" role="status"><span className="loading-ring" /><p>Checking your devices…</p></div>}
        {error && <div className="error-state" role="alert"><span className="state-icon">!</span><div><strong>Couldn’t refresh devices</strong><p>{error}</p></div></div>}
        {!loading && !error && activeView === "manage" && devices.length === 0 && (
          <div className="empty-state">
            <div className="empty-icon" aria-hidden="true"><svg viewBox="0 0 32 32"><path d="M16 3v26l8-7-8-6 8-6-8-7ZM8 10l16 12M8 22l16-12" /></svg></div>
            <h3>{emptyMessage}</h3>
            <p>{emptyMessage === "No connected devices" ? "Connect a Bluetooth device to your PC and refresh to see it here." : "HubDeck will show devices here when Bluetooth is available."}</p>
          </div>
        )}
        {!loading && !error && activeView === "dashboard" && dashboardDeviceCount === 0 && (
          <div className="empty-state">
            <div className="empty-icon" aria-hidden="true"><svg viewBox="0 0 32 32"><path d="M16 3v26l8-7-8-6 8-6-8-7ZM8 10l16 12M8 22l16-12" /></svg></div>
            <h3>{emptyMessage !== "No connected devices" ? emptyMessage : devices.length > 0 ? "Choose devices for your dashboard" : "No connected devices"}</h3>
            <p>{emptyMessage !== "No connected devices" ? "Check your Windows Bluetooth settings, then refresh devices." : devices.length > 0 ? "Select one or more connected devices in Manage Devices to see them here." : "Connect a Bluetooth device, then select it from Manage Devices."}</p>
            <button className="empty-action" type="button" onClick={() => setActiveView("manage")}>Manage Devices</button>
          </div>
        )}
        {!loading && !error && activeView === "manage" && devices.length > 0 && (
          <ul className="device-list">
            {devices.map((device) => (
              <li className="device-card" key={device.id}>
                <label className="selection-control" title={device.isSelected ? "Remove from dashboard" : "Add to dashboard"}>
                  <input
                    type="checkbox"
                    checked={device.isSelected}
                    disabled={updatingSelections.has(device.id)}
                    aria-label={`${device.isSelected ? "Remove" : "Add"} ${displayDeviceName(device.name)} ${device.isSelected ? "from" : "to"} dashboard`}
                    onChange={(event) => void updateSelection(device, event.currentTarget.checked)}
                  />
                </label>
                <div className="device-icon" aria-hidden="true"><svg viewBox="0 0 32 32"><path d="M16 3v26l8-7-8-6 8-6-8-7ZM8 10l16 12M8 22l16-12" /></svg></div>
                <div className="device-info">
                  <div className="device-title-row">
                    <h3>{displayDeviceName(device.name)}</h3>
                    {newDeviceIds.has(device.id) && <span className="new-badge">New</span>}
                  </div>
                  <p>{transportLabel(device.transports)}</p>
                </div>
                <span className="connected-badge"><span />Connected</span>
                <div
                  className={`battery-value${device.batteryPercent === null ? " is-unavailable" : device.batteryPercent <= 20 ? " is-low" : ""}`}
                  role="img"
                  aria-label={device.batteryPercent === null ? "Battery unavailable" : `Battery ${device.batteryPercent}%`}
                >
                  <svg viewBox="0 0 24 24" aria-hidden="true">
                    <path d="M4 7.5h15a1.5 1.5 0 0 1 1.5 1.5v6a1.5 1.5 0 0 1-1.5 1.5H4A1.5 1.5 0 0 1 2.5 15V9A1.5 1.5 0 0 1 4 7.5ZM22 10v4" />
                    {device.batteryPercent !== null && (
                      <rect className="battery-fill" x="4.5" y="9.5" width={Math.min(14, device.batteryPercent * 0.14)} height="5" rx="0.8" />
                    )}
                  </svg>
                  <span>{device.batteryPercent === null ? "Battery unavailable" : `${device.batteryPercent}%`}</span>
                </div>
              </li>
            ))}
          </ul>
        )}
        {!loading && !error && activeView === "dashboard" && dashboardDeviceCount > 0 && (
          <div className="category-list">
            {dashboardGroups.map((group) => (
              <section className="category-section" key={group.category} aria-labelledby={`category-${group.category}`}>
                <div className="category-heading">
                  <h3 id={`category-${group.category}`}>{group.title}</h3>
                  <span>{group.devices.length}</span>
                </div>
                <ul className="device-list dashboard-device-list">
                  {group.devices.map((device) => (
                    <li className="device-card dashboard-device-card" key={device.id}>
                      <div className="device-icon" aria-hidden="true"><svg viewBox="0 0 32 32"><path d="M16 3v26l8-7-8-6 8-6-8-7ZM8 10l16 12M8 22l16-12" /></svg></div>
                      <div className="device-info">
                        <h3>{displayDeviceName(device.name)}</h3>
                        <p>{transportLabel(device.transports)}</p>
                      </div>
                      <span className="connected-badge"><span />Connected</span>
                      <div className={`battery-value${device.batteryPercent === null ? " is-unavailable" : device.batteryPercent <= 20 ? " is-low" : ""}`} role="img" aria-label={device.batteryPercent === null ? "Battery unavailable" : `Battery ${device.batteryPercent}%`}>
                        <svg viewBox="0 0 24 24" aria-hidden="true">
                          <path d="M4 7.5h15a1.5 1.5 0 0 1 1.5 1.5v6a1.5 1.5 0 0 1-1.5 1.5H4A1.5 1.5 0 0 1 2.5 15V9A1.5 1.5 0 0 1 4 7.5ZM22 10v4" />
                          {device.batteryPercent !== null && <rect className="battery-fill" x="4.5" y="9.5" width={Math.min(14, device.batteryPercent * 0.14)} height="5" rx="0.8" />}
                        </svg>
                        <span>{device.batteryPercent === null ? "Battery unavailable" : `${device.batteryPercent}%`}</span>
                      </div>
                    </li>
                  ))}
                </ul>
              </section>
            ))}
          </div>
        )}
        {!loading && !error && <div className="panel-footer"><span className="secure-mark">✓</span>{activeView === "dashboard" ? "Only selected devices connected right now are shown." : "Only connected devices are listed. Your selections are saved for when they reconnect."}</div>}
      </section>

      <footer className="app-footer"><span>HubDeck</span><span>Windows foundation</span></footer>
    </main>
  );
}
