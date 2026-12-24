import { describe, expect, it } from "vitest";
import { formatUptime } from "./format";

describe("formatUptime", () => {
  it.each([
    [0, "0 s"],
    [45.9, "45 s"],
    [185, "3 min 05 s"],
    [7620, "2 h 07 min"],
    [273600, "3 d 4 h"],
    [-5, "0 s"],
  ])("%s s -> %s", (secs, want) => {
    expect(formatUptime(secs)).toBe(want);
  });
});
