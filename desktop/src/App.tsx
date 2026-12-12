import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { displayDeviceName } from "./lib/deviceLabel";
import "./App.css";

type PairedBluetoothDevice = {
  id: string;
  name: string;
  transport: "Bluetooth Classic" | "Bluetooth Low Energy";
};

export default function App() {
  const [devices, setDevices] = useState<PairedBluetoothDevice[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refreshDevices = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const pairedDevices = await invoke<PairedBluetoothDevice[]>("list_paired_bluetooth_devices");
      setDevices(pairedDevices);
    } catch (cause) {
      setError(typeof cause === "string" ? cause : "Bluetooth enumeration failed. Check Windows Bluetooth settings and try again.");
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
          <p className="eyebrow">Development environment validation</p>
          <h1>HubDeck — Bluetooth Smoke Test</h1>
        </div>
        <button className="refresh" type="button" onClick={() => void refreshDevices()} disabled={loading}>
          {loading ? "Refreshing…" : "Refresh Devices"}
        </button>
      </header>

      <section className="panel" aria-labelledby="paired-devices-heading">
        <div className="panel-heading">
          <div>
            <p className="eyebrow">Windows Bluetooth</p>
            <h2 id="paired-devices-heading">Paired Bluetooth Devices</h2>
          </div>
          {!loading && !error && <span className="count">{devices.length}</span>}
        </div>

        {loading && <p className="status" role="status">Loading paired devices…</p>}
        {error && <p className="error" role="alert">{error}</p>}
        {!loading && !error && devices.length === 0 && (
          <p className="empty">No paired Bluetooth devices were returned by Windows.</p>
        )}
        {!loading && !error && devices.length > 0 && (
          <ul className="device-list">
            {devices.map((device) => (
              <li className="device" key={device.id}>
                <span className="device-mark" aria-hidden="true">B</span>
                <span className="device-copy">
                  <strong>{displayDeviceName(device.name)}</strong>
                  <span>{device.transport} · Paired</span>
                </span>
              </li>
            ))}
          </ul>
        )}
      </section>
      <p className="footnote">Temporary technical validation only. Paired state does not confirm an active connection.</p>
    </main>
  );
}

