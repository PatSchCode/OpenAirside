import { describe, expect, it } from "vitest";
import type { FlowStats } from "../src/generated/FlowStats.js";
import { drawFlowPreview, flowCells, visibleFlowLabels } from "./flow-overlay.js";

const sample = (): FlowStats => ({
  tick: 20,
  area: { floor: 1, x0: 10, y0: 20, x1: 15, y1: 23 },
  bucket: 2,
  columns: 3,
  rows: 2,
  origin: { kind: "any" },
  target: null,
  bins: [
    { count: 2, unknownOrigin: 1, waitingTicks: 7 },
    { count: 0, unknownOrigin: 0, waitingTicks: 0 },
    { count: 5, unknownOrigin: 0, waitingTicks: 9 },
    { count: 0, unknownOrigin: 0, waitingTicks: 0 },
    { count: 3, unknownOrigin: 0, waitingTicks: 0 },
    { count: 1, unknownOrigin: 1, waitingTicks: 3 },
  ],
});

describe("flow overlay geometry", () => {
  it("maps occupied bins into their actual cells and clips partial edge bins", () => {
    expect(flowCells(sample())).toEqual([
      { x: 10, y: 20, width: 2, height: 2, count: 2 },
      { x: 14, y: 20, width: 1, height: 2, count: 5 },
      { x: 12, y: 22, width: 2, height: 1, count: 3 },
      { x: 14, y: 22, width: 1, height: 1, count: 1 },
    ]);
  });

  it("only labels sufficiently large, visible bins and limits label count", () => {
    const cells = flowCells(sample());
    const view = { x0: 10, y0: 20, x1: 14, y1: 24 };
    expect(visibleFlowLabels(cells, view, 7, 5)).toEqual([]);
    expect(visibleFlowLabels(cells, view, 16, 5)).toEqual([cells[0], cells[2]]);
    expect(visibleFlowLabels(cells, view, 16, 1)).toEqual([cells[0]]);
  });

  it("draws occupied bins and their counts at their corresponding preview positions", () => {
    const fills: number[][] = [];
    const labels: [string, number, number][] = [];
    const ctx = {
      fillRect: (...args: number[]) => fills.push(args),
      strokeRect: (...args: number[]) => fills.push(args),
      fillText: (text: string, x: number, y: number) => labels.push([text, x, y]),
    } as unknown as CanvasRenderingContext2D;
    drawFlowPreview(ctx, sample(), 100, 60);
    expect(fills).toHaveLength(9);
    expect(fills[1]).toEqual([1.25, 1.25, 37.5, 37.5]);
    expect(labels).toContainEqual(["2", 20, 20]);
    expect(labels).toContainEqual(["5", 90, 20]);
  });
});
