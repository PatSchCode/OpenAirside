import { describe, expect, it } from "vitest";
import type { FlowStats } from "../src/generated/FlowStats.js";
import { FlowAnalysis } from "./flow-analysis.js";

const flow = (): FlowStats => ({
  tick: 10,
  area: { floor: 0, x0: 0, y0: 0, x1: 8, y1: 4 },
  bucket: 4,
  columns: 2,
  rows: 1,
  origin: { kind: "any" },
  target: null,
  bins: [
    { count: 4, unknownOrigin: 1, waitingTicks: 30 },
    { count: 1, unknownOrigin: 0, waitingTicks: 3 },
  ],
});

describe("flow analysis", () => {
  it("captures two comparable snapshots and ignores stale responses", () => {
    let id = 0;
    const model = new FlowAnalysis(() => ++id);
    const first = flow();
    const query = {
      kind: "flow" as const,
      area: first.area,
      bucket: first.bucket,
      origin: first.origin,
      target: first.target,
    };
    expect(model.request(1, "before", query)).toBe(1);
    expect(model.request(1, "before", query)).toBe(0);
    expect(model.receive(2, 1, first)).toBe(false);
    expect(model.receive(1, 1, first)).toBe(true);
    first.bins[0] = { count: 99, unknownOrigin: 0, waitingTicks: 0 };
    expect(model.request(1, "after", query)).toBe(2);
    const later = flow();
    later.tick = 20;
    later.bins[0] = { count: 2, unknownOrigin: 0, waitingTicks: 9 };
    expect(model.receive(1, 2, later)).toBe(true);
    expect(model.comparison?.bins[0]?.count).toBe(-2);
    model.reset();
    expect(model.comparison).toBeUndefined();
    expect(model.before).toBeUndefined();
  });

  it("rejects unmatched response filters and refuses incompatible comparisons", () => {
    let id = 0;
    const model = new FlowAnalysis(() => ++id);
    const initial = flow();
    const query = {
      kind: "flow" as const,
      area: initial.area,
      bucket: initial.bucket,
      origin: initial.origin,
      target: initial.target,
    };
    model.request(1, "before", query);
    expect(model.receive(1, 1, { ...initial, target: 3 })).toBe(false);
    expect(model.before).toBeUndefined();
    model.request(1, "before", query);
    expect(model.receive(1, 2, initial)).toBe(true);
    model.request(1, "after", { ...query, target: 3 });
    expect(model.receive(1, 3, { ...initial, tick: 20, target: 3 })).toBe(false);
    expect(model.comparison).toBeUndefined();
  });

  it("releases a failed query and discards an in-flight query on session change", () => {
    let id = 0;
    const model = new FlowAnalysis(() => ++id);
    const initial = flow();
    const query = {
      kind: "flow" as const,
      area: initial.area,
      bucket: initial.bucket,
      origin: initial.origin,
      target: initial.target,
    };
    expect(model.request(1, "before", query)).toBe(1);
    model.failed(1, 1);
    expect(model.request(1, "before", query)).toBe(2);
    expect(model.request(2, "before", query)).toBe(3);
    expect(model.receive(1, 2, initial)).toBe(false);
    expect(model.receive(2, 3, initial)).toBe(true);
  });
});
