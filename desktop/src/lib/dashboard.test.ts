import { describe, expect, it } from "vitest";
import { groupConnectedDevices, tabEmptyMessage, type ConnectedCandidate } from "./dashboard";

type TestDevice = ConnectedCandidate & { id: string };

const device = (id: string, category: ConnectedCandidate["category"], connectionState: ConnectedCandidate["connectionState"] = "connected"): TestDevice => ({
  id,
  category,
  connectionState,
});

describe("groupConnectedDevices", () => {
  it("hides disconnected and unknown devices and removes empty groups", () => {
    const groups = groupConnectedDevices([
      device("earbuds", "audio"),
      device("disconnected-keyboard", "input", "disconnected"),
      device("unknown-phone", "phone", "unknown"),
    ]);

    expect(groups.map(({ title }) => title)).toEqual(["Audio"]);
    expect(groups[0].devices.map(({ id }) => id)).toEqual(["earbuds"]);
  });

  it("orders only non-empty groups by the requested category list", () => {
    const groups = groupConnectedDevices([
      device("controller", "controller"),
      device("speaker", "audio"),
      device("drive", "storage"),
      device("phone", "phone"),
    ]);

    expect(groups.map(({ title }) => title)).toEqual([
      "Audio", "Phones", "Controllers", "Storage",
    ]);
  });
});

describe("tabEmptyMessage", () => {
  it.each([
    ["bluetooth", "off", "Bluetooth is turned off"],
    ["bluetooth", "on", "No Bluetooth devices connected"],
    ["bluetooth", "noAdapter", "No Bluetooth adapter found"],
    ["bluetooth", "unavailable", "Bluetooth status unavailable"],
    ["usb", "on", "No USB devices connected"],
    ["wifi", "on", "No Wi-Fi devices connected"],
  ] as const)("returns the correct empty state for %s / %s", (tab, state, message) => {
    expect(tabEmptyMessage(tab, state)).toBe(message);
  });
});
