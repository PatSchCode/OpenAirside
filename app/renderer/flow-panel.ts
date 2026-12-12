/** Accessible flow analysis and graphical comparison. */
import type { CellRect } from "../src/generated/CellRect.js";
import type { FlowStats } from "../src/generated/FlowStats.js";
import type { OriginFilter } from "../src/generated/OriginFilter.js";
import type { Query } from "../src/generated/Query.js";
import type { TerminalStationPoint } from "../src/generated/TerminalStationPoint.js";
import { drawFlowPreview } from "./flow-overlay.js";
import { FlowAnalysis } from "./flow-analysis.js";
import type { Localizer } from "./i18n.js";

type FlowQuery = Extract<Query, { kind: "flow" }>;

/** Small accessible panel for collecting comparable aggregate snapshots. */
export class FlowPanel {
  readonly model: FlowAnalysis;
  #session = 0;
  #width = 0;
  #height = 0;
  #floor = 0;
  #stations: readonly TerminalStationPoint[] = [];
  #stationKey = "";
  #origin = "any";
  #target = "";
  #x = "0";
  #y = "0";
  #originFloor = "0";
  #message = "";
  #shown: "before" | "after" | undefined;

  constructor(
    private readonly doc: Document,
    private readonly container: HTMLElement,
    private readonly i18n: Localizer,
    send: (query: FlowQuery) => number,
    private readonly showOverlay: (stats: FlowStats | undefined) => void,
  ) {
    this.model = new FlowAnalysis(send);
    i18n.onChange(() => {
      this.render();
    });
    this.render();
  }

  context(session: number, width: number, height: number, floor: number): void {
    const changed = session !== this.#session;
    const floorChanged = floor !== this.#floor;
    if (changed) {
      this.model.reset();
      this.#session = session;
      this.#message = "";
      this.#stations = [];
      this.#stationKey = "";
      this.#target = "";
      this.#shown = undefined;
    }
    this.#width = width;
    this.#height = height;
    this.#floor = floor;
    if (changed || floorChanged) this.#syncOverlay();
    if (changed) this.render();
  }

  #syncOverlay(): void {
    const stats =
      this.#shown === "before"
        ? this.model.before
        : this.#shown === "after"
          ? this.model.after
          : undefined;
    this.showOverlay(stats?.area.floor === this.#floor ? stats : undefined);
  }

  stations(stations: readonly TerminalStationPoint[]): void {
    const key = stations
      .map(
        (s) =>
          `${String(s.target)}:${s.kind}:${String(s.serviceCell.x)}:${String(s.serviceCell.y)}:${String(s.serviceCell.floor)}`,
      )
      .join("|");
    this.#stations = stations;
    if (key !== this.#stationKey) {
      this.#stationKey = key;
      if (!stations.some((s) => String(s.target) === this.#target)) this.#target = "";
      this.render();
    }
  }

  owns(session: number, id: number): boolean {
    return this.model.owns(session, id);
  }

  receive(session: number, id: number, flow: FlowStats | undefined): void {
    if (flow === undefined || !this.model.receive(session, id, flow)) {
      this.model.failed(session, id);
      this.#message = "ui.flow.incompatible";
    } else {
      this.#message = "";
      this.#shown = this.model.after === undefined ? "before" : "after";
      this.#syncOverlay();
    }
    this.render();
  }

  failed(session: number, id: number): void {
    this.model.failed(session, id);
    this.#message = "ui.flow.failed";
    this.render();
  }

  #request(capture: "before" | "after"): void {
    if (this.#width === 0 || this.#height === 0) return;
    let origin: OriginFilter = { kind: "any" };
    if (this.#origin === "unknown") origin = { kind: "unknown" };
    if (this.#origin === "area") {
      const x = Number(this.#x),
        y = Number(this.#y),
        floor = Number(this.#originFloor);
      if (
        this.#x.trim() === "" ||
        this.#y.trim() === "" ||
        this.#originFloor.trim() === "" ||
        !Number.isInteger(x) ||
        !Number.isInteger(y) ||
        !Number.isInteger(floor) ||
        x < 0 ||
        y < 0 ||
        x >= this.#width ||
        y >= this.#height ||
        floor < -2 ||
        floor > 2
      ) {
        this.#message = "ui.flow.invalidOrigin";
        this.render();
        return;
      }
      origin = { kind: "area", area: { x0: x, y0: y, x1: x + 1, y1: y + 1, floor } };
    }
    const area: CellRect = { floor: this.#floor, x0: 0, y0: 0, x1: this.#width, y1: this.#height };
    const largest = Math.max(this.#width, this.#height);
    const bucket = Math.max(1, 2 ** Math.ceil(Math.log2(largest / 64)));
    const target = this.#target === "" ? null : Number(this.#target);
    const id = this.model.request(this.#session, capture, {
      kind: "flow",
      area,
      bucket,
      origin,
      target,
    });
    if (id !== 0 && capture === "after" && this.#shown === "after") {
      this.#shown = "before";
      this.#syncOverlay();
    }
    this.#message = id === 0 ? "ui.flow.failed" : "ui.flow.pending";
    this.render();
  }

  render(): void {
    const t = this.i18n.t.bind(this.i18n);
    const make = (tag: string, text?: string): HTMLElement => {
      const element = this.doc.createElement(tag);
      if (text !== undefined) element.textContent = text;
      return element;
    };
    const origin = this.doc.createElement("select");
    origin.setAttribute("aria-label", t("ui.flow.origin"));
    for (const [value, key] of [
      ["any", "ui.flow.anyOrigin"],
      ["unknown", "ui.flow.unknownOrigin"],
      ["area", "ui.flow.startCell"],
    ]) {
      const option = this.doc.createElement("option");
      option.value = value ?? "";
      option.textContent = t(key ?? "");
      origin.append(option);
    }
    origin.value = this.#origin;
    origin.addEventListener("change", () => {
      this.#origin = origin.value;
      this.render();
    });
    const target = this.doc.createElement("select");
    target.setAttribute("aria-label", t("ui.flow.target"));
    const all = this.doc.createElement("option");
    all.value = "";
    all.textContent = t("ui.flow.anyTarget");
    target.append(all);
    for (const station of this.#stations) {
      const option = this.doc.createElement("option");
      option.value = String(station.target);
      option.textContent = `${t(`ui.terminal.${station.kind}`)} (${String(station.serviceCell.x)}, ${String(station.serviceCell.y)}, ${String(station.serviceCell.floor)})`;
      target.append(option);
    }
    target.value = this.#target;
    target.addEventListener("change", () => {
      this.#target = target.value;
    });
    const controls = make("div");
    controls.append(origin, target);
    if (this.#origin === "area") {
      for (const [label, value, set] of [
        [
          "X",
          this.#x,
          (v: string) => {
            this.#x = v;
          },
        ],
        [
          "Y",
          this.#y,
          (v: string) => {
            this.#y = v;
          },
        ],
        [
          t("ui.flow.floor"),
          this.#originFloor,
          (v: string) => {
            this.#originFloor = v;
          },
        ],
      ] as const) {
        const input = this.doc.createElement("input");
        input.type = "number";
        input.value = value;
        input.setAttribute("aria-label", label);
        input.addEventListener("input", () => {
          set(input.value);
        });
        controls.append(input);
      }
    }
    const button = (key: string, action: () => void): HTMLButtonElement => {
      const element = this.doc.createElement("button");
      element.type = "button";
      element.disabled = this.model.pending;
      element.textContent = t(key);
      element.addEventListener("click", action);
      return element;
    };
    controls.append(
      button("ui.flow.before", () => {
        this.#request("before");
      }),
      button("ui.flow.after", () => {
        this.#request("after");
      }),
    );
    if (this.model.before !== undefined) {
      controls.append(
        button("ui.flow.showBefore", () => {
          this.#shown = "before";
          this.#syncOverlay();
          this.render();
        }),
      );
      if (this.model.after !== undefined)
        controls.append(
          button("ui.flow.showAfter", () => {
            this.#shown = "after";
            this.#syncOverlay();
            this.render();
          }),
        );
      controls.append(
        button("ui.flow.hideOverlay", () => {
          this.#shown = undefined;
          this.#syncOverlay();
          this.render();
        }),
      );
    }
    const status = make("p", this.#message === "" ? t("ui.flow.help") : t(this.#message));
    status.setAttribute("role", "status");
    const result = make("div");
    const before = this.model.before;
    const after = this.model.after;
    if (before !== undefined) {
      const source =
        before.origin.kind === "any"
          ? t("ui.flow.anyOrigin")
          : before.origin.kind === "unknown"
            ? t("ui.flow.unknownOrigin")
            : `${t("ui.flow.startCell")} (${String(before.origin.area.x0)}, ${String(before.origin.area.y0)}, ${String(before.origin.area.floor)})`;
      const destination =
        before.target === null
          ? t("ui.flow.anyTarget")
          : (() => {
              const station = this.#stations.find((item) => item.target === before.target);
              return station === undefined
                ? t("ui.flow.targetNumber", { target: before.target })
                : `${t(`ui.terminal.${station.kind}`)} (${String(station.serviceCell.x)}, ${String(station.serviceCell.y)}, ${String(station.serviceCell.floor)})`;
            })();
      result.append(
        make(
          "p",
          t("ui.flow.selection", {
            floor: before.area.floor,
            origin: source,
            target: destination,
            size: before.bucket,
          }),
        ),
      );
      result.append(
        make(
          "p",
          after === undefined
            ? t("ui.flow.onlyBefore", { before: before.tick })
            : t("ui.flow.ticks", { before: before.tick, after: after.tick }),
        ),
      );
      const previews = make("div");
      previews.setAttribute("style", "display: flex; gap: 8px");
      for (const [stats, key] of [
        [before, "ui.flow.previewBefore"],
        [after, "ui.flow.previewAfter"],
      ] as const) {
        if (stats === undefined) continue;
        const figure = make("figure");
        figure.setAttribute("style", "margin: 0; min-width: 0; flex: 1");
        const canvas = this.doc.createElement("canvas");
        const ratio = (stats.area.x1 - stats.area.x0) / (stats.area.y1 - stats.area.y0);
        canvas.width = Math.max(1, Math.round(256 * Math.min(1, ratio)));
        canvas.height = Math.max(1, Math.round(256 * Math.min(1, 1 / ratio)));
        canvas.setAttribute("style", "width: 100%; height: auto");
        canvas.setAttribute("aria-label", t(key, { tick: stats.tick }));
        const ctx = canvas.getContext("2d");
        if (ctx != null) drawFlowPreview(ctx, stats, canvas.width, canvas.height);
        figure.append(make("figcaption", t(key, { tick: stats.tick })), canvas);
        previews.append(figure);
      }
      result.append(previews);
      const rows = before.bins.flatMap((bin, i) => {
        const later = after?.bins[i];
        if (bin.count === 0 && (later?.count ?? 0) === 0) return [];
        const x = before.area.x0 + (i % before.columns) * before.bucket;
        const y = before.area.y0 + Math.floor(i / before.columns) * before.bucket;
        return [
          `(${String(x)}, ${String(y)}): ${String(bin.count)} → ${later === undefined ? "–" : String(later.count)}; ${String(bin.waitingTicks / 3)} → ${later === undefined ? "–" : String(later.waitingTicks / 3)} s; ? ${String(bin.unknownOrigin)} → ${later === undefined ? "–" : String(later.unknownOrigin)}`,
        ];
      });
      const list = make("ul");
      for (const row of rows.slice(0, 100)) list.append(make("li", row));
      result.append(list);
      if (rows.length > 100)
        result.append(make("p", t("ui.flow.truncated", { count: rows.length })));
    }
    this.container.replaceChildren(make("h2", t("ui.flow.title")), controls, status, result);
  }
}
