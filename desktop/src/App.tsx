import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { displayDeviceName } from "./lib/deviceLabel";
import "./App.css";

type Device = {
  id: string;
  name: string;
  category: "mobile" | "wearable" | "audio" | "input" | "controller" | "other";
  transports: ("bluetoothClassic" | "bluetoothLowEnergy")[];
  paired: boolean;
  connectionState: "connected" | "disconnected" | "unknown";
  connectionStateReason: string | null;
  batteryPercent: number | null;
  isSelected: boolean;
};

type DeviceListResponse = { devices: Device[] };

export default function App() {
  const [devices, setDevices] = useState<Device[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refreshDevices = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const result = await invoke<DeviceListResponse>("list_bluetooth_devices");
      setDevices(result.devices);
    } catch (cause) {
      setError(typeof cause === "string" ? cause : "Bluetooth enumeration failed. Check Windows Bluetooth settings and retry.");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void refreshDevices();
  }, [refreshDevices]);

  return (
    <main className="page">
      <header className="header">
        <div>
          <p className="eyebrow">Phase 1 · Windows foundation</p>
          <h1>HubDeck — Bluetooth Devices</h1>
        </div>
        <button className="refresh" type="button" onClick={() => void refreshDevices()} disabled={loading}>
          {loading ? "Refreshing…" : "Refresh Devices"}
        </button>
      </header>

      <section className="panel" aria-labelledby="bluetooth-devices-heading">
        <div className="panel-heading">
          <div>
            <p className="eyebrow">Windows Bluetooth</p>
            <h2 id="bluetooth-devices-heading">Bluetooth Devices</h2>
          </div>
          {!loading && !error && <span className="count">{devices.length}</span>}
        </div>

        {loading && <p className="status" role="status">Loading Bluetooth devices…</p>}
        {error && <p className="error" role="alert">{error}</p>}
        {!loading && !error && devices.length === 0 && (
          <p className="empty">Windows returned no paired Bluetooth devices.</p>
        )}
        {!loading && !error && devices.length > 0 && (
          <ul className="device-list">
            {devices.map((device) => (
              <li className="device" key={device.id}>
                <span className="device-mark" aria-hidden="true">B</span>
                <span className="device-copy">
                  <strong>{displayDeviceName(device.name)}</strong>
                  <span>{device.transports.join(" · ")}</span>
                </span>
                <span className={`state state-${device.connectionState}`}>
                  {device.paired ? "Paired · " : ""}{device.connectionState}
                </span>
                <span className="battery">
                  {device.connectionState === "connected" && device.batteryPercent !== null
                    ? `${device.batteryPercent}%`
                    : "Battery unavailable"}
                </span>
                {device.connectionState === "unknown" && device.connectionStateReason && (
                  <span className="device-reason" title={device.connectionStateReason}>
                    Status unavailable
                  </span>
                )}
              </li>
            ))}
          </ul>
        )}
      </section>
      <p className="footnote">Paired state and active connection state are reported separately by Windows.</p>
    </main>
  );
}
