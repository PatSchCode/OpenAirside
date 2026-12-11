/**
 * Client of the port to the core in the renderer (S-1, S-2, S-3; ADR-021):
 * handshake, session, command ids, at most one frame request in flight and
 * acknowledgement of events. Incoming messages are checked before use; the
 * renderer decides nothing about the game state (rule 002).
 */
import type { ClientMessage } from "../src/generated/ClientMessage.js";
import type { Command } from "../src/generated/Command.js";
import type { CoreInfo } from "../src/generated/CoreInfo.js";
import type { CatalogEntry } from "../src/generated/CatalogEntry.js";
import type { Detail } from "../src/generated/Detail.js";
import type { Dictionary } from "../src/generated/Dictionary.js";
import type { EventRecord } from "../src/generated/EventRecord.js";
import type { FrameFilter } from "../src/generated/FrameFilter.js";
import type { Query } from "../src/generated/Query.js";
import type { TickStats } from "../src/generated/TickStats.js";
import type { TerminalStationPoint } from "../src/generated/TerminalStationPoint.js";
import type { FlowStats } from "../src/generated/FlowStats.js";
import type { CellRect } from "../src/generated/CellRect.js";
import { type Frame, readFrame } from "./frame-reader.js";

/** Protocol version of this renderer (core/src/port.rs `PROTOCOL`). */
export const PROTOCOL = 3;
/** A frame request without answer for this long is given up. */
export const FRAME_TIMEOUT_MS = 1000;

/** The part of a `MessagePort` the client needs. */
export interface PortLike {
  postMessage(message: ClientMessage): void;
}

/** Callbacks of the client. */
export interface ClientHandlers {
  welcome(core: CoreInfo, session: number): void;
  incompatible(coreProtocol: number): void;
  sessionStarted(session: number, tick: number): void;
  /** Events in stream order; `session` may be an ended one (answers sent before a switch). */
  events(session: number, events: readonly EventRecord[]): void;
  frame(frame: Frame): void;
  /** Answer of query `id`: a table buffer, a dictionary, a detail or the catalog (S-7). */
  queryResult(id: number, answer: QueryAnswer): void;
  /** Query `id` failed with an S-7 error code. */
  queryError(id: number, code: string): void;
  /** Figures of the tick at `tick`, about once per second (step 2.7). */
  stats(tick: number, stats: TickStats): void;
  /** A message was malformed; counted, never thrown. */
  dropped(reason: string): void;
}

/** Answer of a query; at most one field is set. */
export interface QueryAnswer {
  readonly buf?: ArrayBuffer;
  readonly dictionary?: Dictionary;
  readonly detail?: Detail;
  /** Entries of the session in their fixed order; the index is the number S-1 uses. */
  readonly catalog?: readonly CatalogEntry[];
  /** Station telemetry for the terminal overlay. */
  readonly terminalStations?: readonly TerminalStationPoint[];
  /** Bounded aggregate flow values for one captured tick. */
  readonly flow?: FlowStats;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function isCount(value: unknown): value is number {
  return typeof value === "number" && Number.isInteger(value) && value >= 0;
}

function isFlowArea(a: unknown): a is CellRect {
  return (
    isRecord(a) &&
    isCount(a.x0) &&
    isCount(a.y0) &&
    isCount(a.x1) &&
    isCount(a.y1) &&
    a.x1 <= 2048 &&
    a.y1 <= 2048 &&
    a.x0 < a.x1 &&
    a.y0 < a.y1 &&
    typeof a.floor === "number" &&
    Number.isInteger(a.floor) &&
    a.floor >= -2 &&
    a.floor <= 2
  );
}

function isFlow(value: unknown): value is FlowStats {
  if (
    !isRecord(value) ||
    !isFlowArea(value.area) ||
    !isCount(value.tick) ||
    value.tick > 0xffffffff
  )
    return false;
  const a = value.area;
  if (
    !isRecord(value.origin) ||
    !(
      value.origin.kind === "any" ||
      value.origin.kind === "unknown" ||
      (value.origin.kind === "area" && isFlowArea(value.origin.area))
    ) ||
    !(value.target === null || (isCount(value.target) && value.target <= 255)) ||
    !isCount(value.bucket) ||
    value.bucket < 1 ||
    value.bucket > 64 ||
    (value.bucket & (value.bucket - 1)) !== 0 ||
    !isCount(value.columns) ||
    !isCount(value.rows) ||
    value.columns !== Math.ceil((a.x1 - a.x0) / value.bucket) ||
    value.rows !== Math.ceil((a.y1 - a.y0) / value.bucket) ||
    value.columns * value.rows > 4096 ||
    !Array.isArray(value.bins) ||
    value.bins.length !== value.columns * value.rows
  )
    return false;
  return value.bins.every(
    (bin: unknown) =>
      isRecord(bin) &&
      isCount(bin.count) &&
      bin.count <= 200000 &&
      isCount(bin.unknownOrigin) &&
      bin.unknownOrigin <= bin.count &&
      isCount(bin.waitingTicks) &&
      bin.waitingTicks <= bin.count * 0xffffffff,
  );
}

function isEventRecord(value: unknown): value is EventRecord {
  return (
    isRecord(value) &&
    isCount(value.seq) &&
    isCount(value.tick) &&
    isRecord(value.event) &&
    typeof value.event.kind === "string"
  );
}

const STATS_COUNTS = [
  "ticksPerSecond",
  "stepMeanUs",
  "stepP99Us",
  "stepMaxUs",
  "behindTicks",
  "threads",
  "backgroundThreads",
] as const;

function isTickStats(value: unknown): value is TickStats {
  if (!isRecord(value) || typeof value.recomputing !== "boolean") {
    return false;
  }
  if (!STATS_COUNTS.every((key) => isCount(value[key]))) {
    return false;
  }
  const last = value.lastRecompute;
  return last === undefined || (isRecord(last) && isCount(last.revision) && isCount(last.millis));
}

function eventsOf(value: unknown): EventRecord[] | undefined {
  if (!Array.isArray(value)) {
    return undefined;
  }
  return value.every(isEventRecord) ? value : undefined;
}

function isTerminalStations(value: unknown): value is TerminalStationPoint[] {
  return (
    Array.isArray(value) &&
    value.every(
      (station) =>
        isRecord(station) &&
        typeof station.kind === "string" &&
        ["checkIn", "security", "gate", "exit"].includes(station.kind) &&
        isCount(station.target) &&
        station.target < 255 &&
        isCount(station.queued) &&
        isCount(station.backlog) &&
        station.backlog <= 200000 &&
        isCount(station.serving) &&
        station.serving <= 1 &&
        isCount(station.leaving) &&
        station.leaving <= 1 &&
        isCount(station.completed) &&
        station.completed <= 200000 &&
        isCount(station.maxWaitingTicks) &&
        station.maxWaitingTicks <= 0xffffffff &&
        typeof station.blocked === "boolean" &&
        (station.pathBlockReason === undefined ||
          (station.blocked &&
            (station.pathBlockReason === "staffZone" ||
              station.pathBlockReason === "zoneRule" ||
              station.pathBlockReason === "missingStation" ||
              station.pathBlockReason === "disconnected"))) &&
        isRecord(station.serviceCell) &&
        isCount(station.serviceCell.x) &&
        station.serviceCell.x <= 65535 &&
        isCount(station.serviceCell.y) &&
        station.serviceCell.y <= 65535 &&
        typeof station.serviceCell.floor === "number" &&
        Number.isInteger(station.serviceCell.floor) &&
        station.serviceCell.floor >= -2 &&
        station.serviceCell.floor <= 2 &&
        isCount(station.served) &&
        station.served <= 1 &&
        isCount(station.waitingTicks) &&
        station.waitingTicks <= 200000 * 0xffffffff &&
        isCount(station.capacity) &&
        station.capacity >= 1 &&
        station.capacity <= 256 &&
        station.queued <= station.capacity &&
        station.serving + station.leaving <= 1 &&
        isCount(station.serviceTicks) &&
        station.serviceTicks > 0 &&
        station.serviceTicks <= 65535,
    )
  );
}

/** Protocol state of the renderer side of the port. */
export class CoreClient {
  #session = 0;
  #nextId = 1;
  #lastSeq = 0;
  #frameSince: number | undefined;
  /** World revision of the newest frame the handler processed in this session (S-1 `worldAck`). */
  #worldAck = 0;
  #gaps = 0;
  #nextQuery = 1;
  /** Table queries in flight by panel (S-7 "Drosselung"). */
  readonly #panels = new Map<number, number>();
  readonly #queryPanel = new Map<number, number>();

  constructor(
    private readonly port: PortLike,
    private readonly handlers: ClientHandlers,
    private readonly now: () => number = () => performance.now(),
  ) {}

  /** Session of the handshake; 0 before `welcome`. */
  get session(): number {
    return this.#session;
  }

  /** Gaps seen in the `seq` numbering (lost events, S-3). */
  get gaps(): number {
    return this.#gaps;
  }

  /** Sends `hello`. */
  start(): void {
    this.port.postMessage({ type: "hello", protocol: PROTOCOL });
  }

  /** Sends a command and returns its id, or 0 before the handshake. */
  send(command: Command): number {
    if (this.#session === 0) {
      return 0;
    }
    const id = this.#nextId;
    this.#nextId += 1;
    this.port.postMessage({ type: "command", session: this.#session, id, command });
    return id;
  }

  /**
   * Sends a query and returns its id, or 0 before the handshake or while a
   * table query of the same panel is on its way (one per panel, S-7).
   */
  query(query: Query): number {
    if (this.#session === 0) {
      return 0;
    }
    if (query.kind === "table" && this.#panels.has(query.panel)) {
      return 0;
    }
    const id = this.#nextQuery;
    this.#nextQuery += 1;
    if (query.kind === "table") {
      this.#panels.set(query.panel, id);
      this.#queryPanel.set(id, query.panel);
    }
    this.port.postMessage({ type: "query", session: this.#session, id, query });
    return id;
  }

  /**
   * Asks for the newest frame unless one is on its way. Returns `true` if a
   * request was sent.
   */
  requestFrame(filter: FrameFilter): boolean {
    if (this.#session === 0) {
      return false;
    }
    const now = this.now();
    if (this.#frameSince !== undefined && now - this.#frameSince < FRAME_TIMEOUT_MS) {
      return false;
    }
    this.#frameSince = now;
    this.port.postMessage({
      type: "frameRequest",
      session: this.#session,
      filter,
      ack: this.#lastSeq,
      worldAck: this.#worldAck,
    });
    return true;
  }

  /** Handles a message from the core. */
  handle(data: unknown): void {
    if (!isRecord(data) || typeof data.type !== "string") {
      this.handlers.dropped("unreadable");
      return;
    }
    if (this.#session === 0 && data.type !== "welcome" && data.type !== "incompatible") {
      this.handlers.dropped("beforeHandshake");
      return;
    }
    switch (data.type) {
      case "welcome":
        if (isCount(data.protocol) && data.protocol !== PROTOCOL) {
          this.#begin(0);
          this.handlers.incompatible(data.protocol);
          return;
        }
        if (
          data.protocol === PROTOCOL &&
          isCount(data.session) &&
          data.session > 0 &&
          isRecord(data.core)
        ) {
          this.#begin(data.session);
          this.handlers.welcome(data.core as unknown as CoreInfo, data.session);
          return;
        }
        break;
      case "incompatible":
        if (isCount(data.protocol)) {
          this.handlers.incompatible(data.protocol);
          return;
        }
        break;
      case "sessionStarted":
        if (isCount(data.session) && isCount(data.tick)) {
          this.#begin(data.session);
          this.handlers.sessionStarted(data.session, data.tick);
          return;
        }
        break;
      case "events": {
        const events = eventsOf(data.events);
        if (isCount(data.session) && events !== undefined) {
          this.#deliver(data.session, events);
          if (data.session === this.#session && events.length > 0) {
            this.port.postMessage({
              type: "eventsAck",
              session: this.#session,
              seq: this.#lastSeq,
            });
          }
          return;
        }
        break;
      }
      case "queryResult":
        if (isCount(data.id) && data.session === this.#session) {
          this.#settle(data.id);
          const answer: QueryAnswer =
            data.buf instanceof ArrayBuffer
              ? { buf: data.buf }
              : isRecord(data.dictionary)
                ? { dictionary: data.dictionary as unknown as Dictionary }
                : isRecord(data.detail)
                  ? { detail: data.detail as unknown as Detail }
                  : Array.isArray(data.catalog) && data.catalog.every(isRecord)
                    ? { catalog: data.catalog as unknown as CatalogEntry[] }
                    : isTerminalStations(data.terminalStations)
                      ? { terminalStations: data.terminalStations }
                      : isFlow(data.flow)
                        ? { flow: data.flow }
                        : {};
          this.handlers.queryResult(data.id, answer);
          return;
        }
        break;
      case "queryError":
        if (isCount(data.id) && typeof data.code === "string" && data.session === this.#session) {
          this.#settle(data.id);
          this.handlers.queryError(data.id, data.code);
          return;
        }
        break;
      case "coreStats":
        if (data.session === this.#session && isCount(data.tick) && isTickStats(data.stats)) {
          this.handlers.stats(data.tick, data.stats);
          return;
        }
        break;
      case "frame": {
        const events = eventsOf(data.events);
        if (isCount(data.session) && events !== undefined && data.buf instanceof ArrayBuffer) {
          this.#frameSince = undefined;
          this.#deliver(data.session, events);
          const result = readFrame(data.buf);
          if (!result.ok) {
            this.handlers.dropped(`frame: ${result.error}`);
            return;
          }
          this.handlers.frame(result.frame);
          // Acknowledged only after the handler returned, i.e. the blocks are drawn.
          if (data.session === this.#session && result.frame.header.worldRevision !== 0) {
            this.#worldAck = result.frame.header.worldRevision;
          }
          return;
        }
        break;
      }
    }
    this.handlers.dropped(data.type);
  }

  #settle(id: number): void {
    const panel = this.#queryPanel.get(id);
    if (panel !== undefined) {
      this.#queryPanel.delete(id);
      this.#panels.delete(panel);
    }
  }

  #begin(session: number): void {
    this.#session = session;
    this.#nextId = 1;
    this.#nextQuery = 1;
    this.#panels.clear();
    this.#queryPanel.clear();
    this.#lastSeq = 0;
    this.#worldAck = 0;
    this.#frameSince = undefined;
  }

  #deliver(session: number, events: readonly EventRecord[]): void {
    if (session === this.#session) {
      for (const record of events) {
        if (record.seq !== this.#lastSeq + 1) {
          this.#gaps += 1;
        }
        this.#lastSeq = record.seq;
      }
    }
    if (events.length > 0) {
      this.handlers.events(session, events);
    }
  }
}
