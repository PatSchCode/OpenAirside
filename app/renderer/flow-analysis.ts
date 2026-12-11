import type { Query } from "../src/generated/Query.js";
import type { FlowStats } from "../src/generated/FlowStats.js";
import { compareFlow, type FlowComparison } from "./flow-comparison.js";

type FlowQuery = Extract<Query, { kind: "flow" }>;
type Capture = "before" | "after";

/** State machine for explicitly requested flow snapshots. */
export class FlowAnalysis {
  before: FlowStats | undefined;
  after: FlowStats | undefined;
  comparison: FlowComparison | undefined;
  #session = 0;
  #pending: { id: number; session: number; capture: Capture; query: FlowQuery } | undefined;

  constructor(private readonly send: (query: FlowQuery) => number) {}

  owns(session: number, id: number): boolean {
    return this.#pending?.session === session && this.#pending.id === id;
  }

  get pending(): boolean {
    return this.#pending !== undefined;
  }

  request(session: number, capture: Capture, query: FlowQuery): number {
    if (session === 0) return 0;
    if (session !== this.#session) {
      this.reset();
      this.#session = session;
    }
    if (this.#pending !== undefined) return 0;
    const id = this.send(query);
    if (id !== 0) {
      this.#pending = { id, session, capture, query: structuredClone(query) };
      if (capture === "after") {
        this.after = undefined;
        this.comparison = undefined;
      }
    }
    return id;
  }

  receive(session: number, id: number, flow: FlowStats): boolean {
    const pending = this.#pending;
    if (pending?.session !== session || pending.id !== id) return false;
    this.#pending = undefined;
    const requested = {
      ...flow,
      area: pending.query.area,
      bucket: pending.query.bucket,
      origin: pending.query.origin,
      target: pending.query.target,
    };
    if (compareFlow(requested, flow) === undefined) return false;
    if (pending.capture === "before") {
      this.before = structuredClone(flow);
      this.after = undefined;
      this.comparison = undefined;
      return true;
    }
    if (this.before === undefined) return false;
    const comparison = compareFlow(this.before, flow);
    if (comparison === undefined) return false;
    this.after = structuredClone(flow);
    this.comparison = comparison;
    return true;
  }

  failed(session: number, id: number): void {
    if (this.#pending?.session === session && this.#pending.id === id) this.#pending = undefined;
  }

  reset(): void {
    this.#session = 0;
    this.#pending = undefined;
    this.before = undefined;
    this.after = undefined;
    this.comparison = undefined;
  }
}
