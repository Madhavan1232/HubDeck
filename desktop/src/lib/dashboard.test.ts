import { describe, expect, it } from "vitest";
import { groupDashboardDevices, type DashboardCandidate } from "./dashboard";

type TestDevice = DashboardCandidate & { id: string };

const device = (id: string, category: DashboardCandidate["category"], isSelected: boolean, connectionState: DashboardCandidate["connectionState"] = "connected"): TestDevice => ({
  id,
  category,
  isSelected,
  connectionState,
});

describe("groupDashboardDevices", () => {
  it("includes only selected, currently connected devices", () => {
    const groups = groupDashboardDevices([
      device("selected-connected", "audio", true),
      device("unselected-connected", "mobile", false),
      device("selected-disconnected", "wearable", true, "disconnected"),
      device("selected-unknown", "input", true, "unknown"),
    ]);

    expect(groups).toHaveLength(1);
    expect(groups[0].devices.map(({ id }) => id)).toEqual(["selected-connected"]);
  });

  it("groups eligible devices in the planned category order", () => {
    const groups = groupDashboardDevices([
      device("controller", "controller", true),
      device("speaker", "audio", true),
      device("phone", "mobile", true),
      device("keyboard", "input", true),
      device("watch", "wearable", true),
      device("other", "other", true),
    ]);

    expect(groups.map(({ title }) => title)).toEqual([
      "Mobile", "Wearables", "Audio", "Input", "Controllers", "Other",
    ]);
  });
});
