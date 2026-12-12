export function displayDeviceName(name: string): string {
  const trimmed = name.trim();
  return trimmed.length > 0 ? trimmed : "Unnamed device";
}
