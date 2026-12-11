import { describe, expect, it, vi } from "vitest";
import type { FlowStats } from "../src/generated/FlowStats.js";
import type { TerminalStationPoint } from "../src/generated/TerminalStationPoint.js";
import { FlowPanel } from "./flow-panel.js";
import { Localizer } from "./i18n.js";

class Element {
  textContent = "";
  value = "";
  type = "";
  disabled = false;
  children: Element[] = [];
  attributes = new Map<string, string>();
  listeners = new Map<string, () => void>();
  constructor(readonly tag: string) {}
  getContext(): null {
    return null;
  }
  append(...elements: Element[]): void {
    this.children.push(...elements);
  }
  replaceChildren(...elements: Element[]): void {
    this.children = elements;
  }
  setAttribute(name: string, value: string): void {
    this.attributes.set(name, value);
  }
  addEventListener(name: string, listener: () => void): void {
    this.listeners.set(name, listener);
  }
  fire(name: string): void {
    if (!this.disabled) this.listeners.get(name)?.();
  }
  get text(): string {
    return this.textContent + this.children.map((c) => c.text).join(" ");
  }
  find(test: (element: Element) => boolean): Element | undefined {
    if (test(this)) return this;
    for (const child of this.children) {
      const found = child.find(test);
      if (found !== undefined) return found;
    }
    return undefined;
  }
  button(text: string): Element {
    const found = this.find((element) => element.tag === "button" && element.textContent === text);
    if (found === undefined) throw new Error(`button ${text} not found`);
    return found;
  }
}

describe("flow panel", () => {
  it("captures comparable snapshots and displays actual ticks and unknown origins", () => {
    const doc = { createElement: (tag: string) => new Element(tag) } as unknown as Document;
    const box = new Element("aside");
    const send = vi.fn().mockReturnValueOnce(1).mockReturnValueOnce(2);
    const overlay = vi.fn();
    const panel = new FlowPanel(
      doc,
      box as unknown as HTMLElement,
      new Localizer("de"),
      send,
      overlay,
    );
    panel.context(3, 64, 64, 0);
    box.button("Vorher aufnehmen").fire("click");
    expect(send).toHaveBeenLastCalledWith({
      kind: "flow",
      area: { floor: 0, x0: 0, y0: 0, x1: 64, y1: 64 },
      bucket: 1,
      origin: { kind: "any" },
      target: null,
    });
    expect(box.text).toContain("Aufnahme läuft");
    const bins = Array.from({ length: 4096 }, () => ({
      count: 0,
      unknownOrigin: 0,
      waitingTicks: 0,
    }));
    bins[0] = { count: 3, unknownOrigin: 1, waitingTicks: 9 };
    const before: FlowStats = {
      tick: 20,
      area: { floor: 0, x0: 0, y0: 0, x1: 64, y1: 64 },
      bucket: 1,
      origin: { kind: "any" },
      target: null,
      columns: 64,
      rows: 64,
      bins,
    };
    panel.receive(3, 1, before);
    expect(box.text).toContain("Vorher: Tick 20; Nachher-Aufnahme fehlt");
    expect(overlay).toHaveBeenLastCalledWith(before);
    box.button("Nachher aufnehmen").fire("click");
    const after = structuredClone(before);
    after.tick = 50;
    after.bins[0] = { count: 1, unknownOrigin: 0, waitingTicks: 3 };
    panel.receive(3, 2, after);
    expect(overlay).toHaveBeenLastCalledWith(after);
    expect(box.text).toContain("Vorher: Tick 20; nachher: Tick 50");
    expect(box.text).toContain("(0, 0): 3 → 1; 3 → 1 s; ? 1 → 0");
    box.button("Vorher auf Karte").fire("click");
    expect(overlay).toHaveBeenLastCalledWith(before);
    panel.context(3, 64, 64, 1);
    expect(overlay).toHaveBeenLastCalledWith(undefined);
    panel.context(3, 64, 64, 0);
    expect(overlay).toHaveBeenLastCalledWith(before);
    panel.context(4, 64, 64, 0);
    expect(box.text).not.toContain("Vorher: Tick 20");
    expect(overlay).toHaveBeenLastCalledWith(undefined);
  });

  it("sends origin and station filters and rejects an invalid start cell", () => {
    const doc = { createElement: (tag: string) => new Element(tag) } as unknown as Document;
    const box = new Element("aside");
    const send = vi.fn().mockReturnValue(4);
    const panel = new FlowPanel(
      doc,
      box as unknown as HTMLElement,
      new Localizer("de"),
      send,
      vi.fn(),
    );
    panel.context(2, 64, 64, 0);
    panel.stations([
      {
        kind: "checkIn",
        target: 5,
        serviceCell: { x: 10, y: 12, floor: 0 },
      } as TerminalStationPoint,
    ]);
    const target = box.find(
      (element) =>
        element.tag === "select" && element.attributes.get("aria-label") === "Aktuelles Ziel",
    );
    if (target === undefined) throw new Error("target selector missing");
    target.value = "5";
    target.fire("change");
    const origin = box.find(
      (element) => element.tag === "select" && element.attributes.get("aria-label") === "Herkunft",
    );
    if (origin === undefined) throw new Error("origin selector missing");
    origin.value = "unknown";
    origin.fire("change");
    box.button("Vorher aufnehmen").fire("click");
    expect(send.mock.calls[0]?.[0]).toMatchObject({ origin: { kind: "unknown" }, target: 5 });
    panel.failed(2, 4);
    const source = box.find(
      (element) => element.tag === "select" && element.attributes.get("aria-label") === "Herkunft",
    );
    if (source === undefined) throw new Error("origin selector missing");
    source.value = "area";
    source.fire("change");
    const x = box.find(
      (element) => element.tag === "input" && element.attributes.get("aria-label") === "X",
    );
    if (x === undefined) throw new Error("origin x missing");
    x.value = "999";
    x.fire("input");
    box.button("Vorher aufnehmen").fire("click");
    expect(box.text).toContain("Bitte ein gültiges Startfeld");
    expect(send).toHaveBeenCalledTimes(1);
  });
});
