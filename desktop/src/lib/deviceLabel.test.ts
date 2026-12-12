import { describe, expect, it } from "vitest";
import { displayDeviceName } from "./deviceLabel";

describe("displayDeviceName", () => {
  it("keeps a readable device name", () => {
    expect(displayDeviceName("  Living Room Speaker  ")).toBe("Living Room Speaker");
  });

  it("provides a fallback for an empty device name", () => {
    expect(displayDeviceName("  ")).toBe("Unnamed device");
  });
});
