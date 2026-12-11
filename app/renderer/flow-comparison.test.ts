import { describe, expect, it } from "vitest";
import type { FlowStats } from "../src/generated/FlowStats.js";
import { compareFlow, FlowComparisonSession } from "./flow-comparison.js";

const sample = (): FlowStats => ({
  tick: 10,
  area: { floor: 0, x0: 0, y0: 0, x1: 8, y1: 4 },
  bucket: 4,
  origin: { kind: "any" },
  target: null,
  columns: 2,
  rows: 1,
  bins: [
    { count: 4, unknownOrigin: 1, waitingTicks: 30 },
    { count: 1, unknownOrigin: 0, waitingTicks: 3 },
  ],
});

describe("flow comparison", () => {
  it("compares corresponding bins at two actual ticks", () => {
    const before = sample();
    const after = sample();
    after.tick = 20;
    after.bins[0] = { count: 2, unknownOrigin: 0, waitingTicks: 9 };
    const comparison = compareFlow(before, after);
    expect(comparison?.beforeTick).toBe(10);
    expect(comparison?.afterTick).toBe(20);
    expect(comparison?.bins[0]).toEqual({ count: -2, unknownOrigin: -1, waitingTicks: -21 });
    expect(comparison?.bins[1]).toEqual({ count: 0, unknownOrigin: 0, waitingTicks: 0 });
  });

  it("refuses comparisons with different area, resolution, filter or bin count", () => {
    const before = sample();
    for (const changed of [
      { area: { ...before.area, x0: 1 } },
      { bucket: 2 },
      { target: 3 },
      { origin: { kind: "unknown" } as const },
      { bins: before.bins.slice(0, 1) },
      { tick: 9 },
    ]) {
      expect(compareFlow(before, { ...sample(), ...changed })).toBeUndefined();
    }
  });

  it("keeps the first measurement stable and never compares different sessions", () => {
    const state = new FlowComparisonSession();
    const before = sample();
    state.capture(3, before);
    before.bins[0] = { count: 99, unknownOrigin: 0, waitingTicks: 0 };
    const after = sample();
    after.tick = 20;
    after.bins[0] = { count: 2, unknownOrigin: 0, waitingTicks: 9 };
    expect(state.compare(3, after)?.bins[0]?.count).toBe(-2);
    expect(state.compare(4, after)).toBeUndefined();
    state.reset();
    expect(state.compare(3, after)).toBeUndefined();
  });
});
