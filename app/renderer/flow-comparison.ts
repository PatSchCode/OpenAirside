import type { FlowStats } from "../src/generated/FlowStats.js";
import type { CellRect } from "../src/generated/CellRect.js";
import type { OriginFilter } from "../src/generated/OriginFilter.js";

/** Changes of the same bins between two snapshots. */
export interface FlowComparison {
  beforeTick: number;
  afterTick: number;
  bins: { count: number; unknownOrigin: number; waitingTicks: number }[];
}

/** Comparison state is tied to a single simulation session. */
export class FlowComparisonSession {
  #session = 0;
  #before: FlowStats | undefined;

  capture(session: number, stats: FlowStats): void {
    this.#session = session;
    this.#before = structuredClone(stats);
  }

  compare(session: number, stats: FlowStats): FlowComparison | undefined {
    return session !== 0 && session === this.#session && this.#before !== undefined
      ? compareFlow(this.#before, stats)
      : undefined;
  }

  reset(): void {
    this.#session = 0;
    this.#before = undefined;
  }
}

function sameArea(a: CellRect, b: CellRect): boolean {
  return a.floor === b.floor && a.x0 === b.x0 && a.x1 === b.x1 && a.y0 === b.y0 && a.y1 === b.y1;
}

function sameOrigin(a: OriginFilter, b: OriginFilter): boolean {
  if (a.kind !== b.kind) return false;
  return a.kind !== "area" || (b.kind === "area" && sameArea(a.area, b.area));
}

/** Compare only matching areas, resolutions and filters, in chronological order. */
export function compareFlow(before: FlowStats, after: FlowStats): FlowComparison | undefined {
  if (
    !sameArea(before.area, after.area) ||
    before.bucket !== after.bucket ||
    before.columns !== after.columns ||
    before.rows !== after.rows ||
    before.target !== after.target ||
    !sameOrigin(before.origin, after.origin) ||
    before.bins.length !== after.bins.length ||
    after.tick < before.tick
  )
    return undefined;
  return {
    beforeTick: before.tick,
    afterTick: after.tick,
    bins: before.bins.map((old, i) => {
      const current = after.bins[i];
      if (current === undefined) throw new Error("inconsistent flow bins");
      return {
        count: current.count - old.count,
        unknownOrigin: current.unknownOrigin - old.unknownOrigin,
        waitingTicks: current.waitingTicks - old.waitingTicks,
      };
    }),
  };
}
