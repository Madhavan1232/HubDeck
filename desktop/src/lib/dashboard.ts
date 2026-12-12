export type DeviceCategory = "mobile" | "wearable" | "audio" | "input" | "controller" | "other";

export type DashboardCandidate = {
  category: DeviceCategory;
  connectionState: "connected" | "disconnected" | "unknown";
  isSelected: boolean;
};

export type DashboardGroup<T extends DashboardCandidate> = {
  category: DeviceCategory;
  title: string;
  devices: T[];
};

const CATEGORY_ORDER: { category: DeviceCategory; title: string }[] = [
  { category: "mobile", title: "Mobile" },
  { category: "wearable", title: "Wearables" },
  { category: "audio", title: "Audio" },
  { category: "input", title: "Input" },
  { category: "controller", title: "Controllers" },
  { category: "other", title: "Other" },
];

export function groupDashboardDevices<T extends DashboardCandidate>(devices: T[]): DashboardGroup<T>[] {
  const eligible = devices.filter((device) => device.isSelected && device.connectionState === "connected");
  return CATEGORY_ORDER.flatMap(({ category, title }) => {
    const groupedDevices = eligible.filter((device) => device.category === category);
    return groupedDevices.length > 0 ? [{ category, title, devices: groupedDevices }] : [];
  });
}
