import { mkdtempSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { _electron as electron, expect, test } from "@playwright/test";
import { linuxLaunchArgs } from "./linux-launch-args.js";

const packaged = process.env.OPENAIRSIDE_E2E_EXECUTABLE;
for (const language of ["de", "en"]) {
  test(`visible terminal lesson in ${language}`, async () => {
    test.setTimeout(120_000);
    const app = await electron.launch({
      ...(packaged === undefined ? {} : { executablePath: packaged }),
      args: [
        ...(packaged === undefined ? ["."] : []),
        ...linuxLaunchArgs,
        `--user-data-dir=${mkdtempSync(path.join(os.tmpdir(), "openairside-e2e-lesson-"))}`,
      ],
    });
    try {
      const window = await app.firstWindow();
      const pageErrors = new Set<string>();
      window.on("pageerror", (error) => {
        if (!pageErrors.has(error.message)) console.log("terminal page error", error.stack);
        pageErrors.add(error.message);
      });
      const root = window.locator("#root");
      await expect(root).toHaveAttribute("data-ready", "true");
      // The core's first welcome reloads the locale and can replace an open form.
      await expect(root).toHaveAttribute("data-base-pack", "loaded", { timeout: 20_000 });
      await expect(root).toHaveAttribute("data-world-complete", "true", { timeout: 20_000 });
      const graphics = window.locator("#hud");
      await expect(graphics).toContainText(
        process.platform === "linux" ? /WebGL2 [^\n]*SwiftShader/i : /WebGL2 /,
      );
      // Change language using the real settings form; no console or private game API.
      await window.locator("#settings-button").click();
      await window.locator('#settings select[name="language"]').selectOption(language);
      await window.locator('#settings button[type="submit"]').click();
      await expect(window.locator("html")).toHaveAttribute("lang", language);
      await window.locator('#settings button[type="button"]').click();
      const terminal = window.locator("#terminal");
      await expect(terminal).toBeVisible();
      const de = language === "de";
      await terminal
        .getByRole("button", {
          name: de ? "Erste Terminallektion starten" : "Start first terminal lesson",
          exact: true,
        })
        .click();
      const resume = terminal.getByRole("button", {
        name: de ? "Start / Fortsetzen" : "Start / Resume",
        exact: true,
      });
      await expect(resume).toBeEnabled();
      await expect(terminal).toContainText(de ? "Aktive Reisen: 80" : "Active journeys: 80");
      await resume.click();
      const pause = terminal.getByRole("button", { name: "Pause", exact: true });
      await expect(pause).toBeEnabled();
      await pause.click();
      await expect(resume).toBeEnabled();
      // Observe the backlog at normal speed, then freeze it while testing the
      // rejected and accepted clicks. Software rendering can delay click actionability.
      await resume.click();
      const upgrade = terminal.getByRole("button", {
        name: de ? "Kontrolle schneller bedienen" : "Speed up security service",
        exact: true,
      });
      await expect(upgrade).toBeEnabled({ timeout: 60_000 });
      await expect(terminal).toContainText(
        de ? "mindestens acht Personen" : "at least eight people",
      );
      await pause.click();
      await expect(resume).toBeEnabled();
      await expect(upgrade).toBeEnabled();
      if (!de) {
        await window.getByRole("button", { name: "Passenger flows" }).click();
        await window.getByRole("button", { name: "Capture before" }).click();
        const preview = window.locator('#flow canvas[aria-label^="Before grid overview"]');
        await expect(preview).toBeVisible({ timeout: 30_000 });
        const containsRed = await preview.evaluate((canvas: HTMLCanvasElement) => {
          const ctx = canvas.getContext("2d");
          if (ctx === null) return false;
          const pixels = ctx.getImageData(0, 0, canvas.width, canvas.height).data;
          for (let i = 0; i < pixels.length; i += 4) {
            if ((pixels[i] ?? 0) > (pixels[i + 1] ?? 0) + 15) return true;
          }
          return false;
        });
        expect(containsRed).toBe(true);
        await window.getByRole("button", { name: "Hide overlay" }).click();
        await window.getByRole("button", { name: "Passenger flows" }).click();
      }
      // Inject failures at the existing port boundary; there is no product test API.
      await window.evaluate(() => {
        const original = Reflect.get(MessagePort.prototype, "postMessage") as (
          this: MessagePort,
          message: unknown,
          options?: StructuredSerializeOptions,
        ) => void;
        const wrapped = new WeakSet<MessagePort>();
        let rejectOnce = true;
        MessagePort.prototype.postMessage = function (
          message: unknown,
          transfer: Transferable[] | StructuredSerializeOptions = [],
        ): void {
          const data = message as {
            type?: string;
            command?: { kind?: string };
            query?: { kind?: string };
          };
          if (
            !wrapped.has(this) &&
            data.type === "query" &&
            data.query?.kind === "terminalStations"
          ) {
            wrapped.add(this);
            const handler = this.onmessage;
            this.onmessage = (event: MessageEvent<unknown>) => {
              const answer = event.data as {
                type?: string;
                session?: number;
                id?: number;
                terminalStations?: Record<string, unknown>[];
              };
              if (
                answer.type === "queryResult" &&
                answer.terminalStations !== undefined &&
                answer.session !== undefined &&
                answer.id !== undefined
              ) {
                const fake = answer.terminalStations.map((s) => ({
                  ...s,
                  backlog: 0,
                  queued: 0,
                  serving: 0,
                  leaving: 0,
                  blocked: false,
                  completed: s.kind === "gate" || s.kind === "exit" ? 40 : 0,
                }));
                handler?.call(
                  this,
                  new MessageEvent("message", {
                    data: { ...answer, session: answer.session - 1, terminalStations: fake },
                  }),
                );
                handler?.call(
                  this,
                  new MessageEvent("message", {
                    data: { ...answer, id: answer.id + 100_000, terminalStations: fake },
                  }),
                );
                const root = document.getElementById("root");
                const status =
                  document.querySelector('#terminal [role="status"]')?.textContent ?? "";
                if (root !== null) {
                  root.dataset.injectedTerminalAnswers = String(
                    Number(root.dataset.injectedTerminalAnswers ?? 0) + 2,
                  );
                  if (status.includes("Lesson complete") || status.includes("Lektion geschafft"))
                    root.dataset.falseTerminalCompletion = "true";
                }
              }
              handler?.call(this, event);
            };
          }
          if (
            rejectOnce &&
            data.type === "command" &&
            data.command?.kind === "setStationServiceTicks"
          ) {
            rejectOnce = false;
            original.call(
              this,
              { ...data, command: { ...data.command, serviceTicks: 0 } },
              Array.isArray(transfer) ? { transfer } : transfer,
            );
          } else original.call(this, message, Array.isArray(transfer) ? { transfer } : transfer);
        };
      });
      await upgrade.click();
      await expect(terminal).toContainText(
        de ? "Befehl enthält einen ungültigen Wert" : "command has an invalid value",
      );
      await expect(terminal).not.toContainText(de ? "Lektion geschafft" : "Lesson complete");
      await expect(upgrade).toBeEnabled();
      await upgrade.click();
      await expect(upgrade).toBeDisabled();
      await expect(terminal).toContainText(de ? "Änderung bestätigt" : "Change confirmed");
      await terminal
        .getByRole("button", { name: de ? "Zeitraffer (3×)" : "Fast forward (3×)", exact: true })
        .click();
      await expect
        .poll(async () =>
          Number(await window.locator("#root").getAttribute("data-injected-terminal-answers")),
        )
        .toBeGreaterThan(0);
      await expect(window.locator("#root")).not.toHaveAttribute(
        "data-false-terminal-completion",
        "true",
      );
      await expect(terminal).toContainText(de ? "Lektion geschafft" : "Lesson complete", {
        timeout: 60_000,
      });
      await expect(terminal).toContainText(de ? "Aktive Reisen: 0" : "Active journeys: 0");
      await terminal
        .getByRole("button", { name: de ? "Lektion neu starten" : "Restart lesson", exact: true })
        .click();
      await expect(resume).toBeEnabled();
      await expect(terminal).toContainText(de ? "Aktive Reisen: 80" : "Active journeys: 80");
      await expect(terminal).not.toContainText(de ? "Lektion geschafft" : "Lesson complete");
      await expect(window.locator("#log")).not.toContainText("dropped world section");
      console.log(
        "terminal graphics",
        (await window.locator("#hud").innerText()).split("\n").at(-1),
      );
      expect([...pageErrors]).toEqual([]);
      if (!de) {
        // Reproduce a changed window viewport after camera focus. The camera keeps its
        // world origin; canvas size alone no longer identifies the world centre.
        await window.setViewportSize({ width: 1280, height: 700 });
        await expect
          .poll(async () => (await window.locator("#root canvas").boundingBox())?.height)
          .toBe(700);
        // Feed legal S-1 drawing records to the real Pixi view. Compare rendered pixels,
        // including reuse of previously transparent pool entries. No renderer internals.
        await window.evaluate(() => {
          let mode = 0;
          let camera: { x0: number; y0: number; x1: number; y1: number } | undefined;
          globalThis.addEventListener("terminal-render-fixture", (event) => {
            mode = (event as CustomEvent<number>).detail;
          });
          const original = Reflect.get(MessagePort.prototype, "postMessage") as (
            this: MessagePort,
            message: unknown,
            options?: StructuredSerializeOptions,
          ) => void;
          let attached = false;
          MessagePort.prototype.postMessage = function (
            message: unknown,
            transfer: Transferable[] | StructuredSerializeOptions = [],
          ): void {
            const request = message as {
              type?: string;
              filter?: { view?: { x0: number; y0: number; x1: number; y1: number } };
            };
            if (request.type === "frameRequest") camera = request.filter?.view;
            if (!attached && (message as { type?: string }).type === "frameRequest") {
              attached = true;
              const handler = this.onmessage;
              this.onmessage = (event: MessageEvent<unknown>) => {
                const data = event.data as { type?: string; buf?: ArrayBuffer };
                if (data.type !== "frame" || data.buf === undefined || camera === undefined) {
                  handler?.call(this, event);
                  return;
                }
                const old = new DataView(data.buf);
                const worldAt = 48 + old.getUint32(20, true) * 8;
                const buf = new ArrayBuffer(48 + 6 * 8 + data.buf.byteLength - worldAt);
                const bytes = new Uint8Array(buf);
                bytes.set(new Uint8Array(data.buf, 0, 48));
                bytes.set(new Uint8Array(data.buf, worldAt), 48 + 6 * 8);
                const view = new DataView(buf);
                view.setUint32(20, 6, true);
                const root = document.getElementById("root");
                if (root === null) throw new Error("missing root");
                const zoom = root.clientWidth / (camera.x1 - camera.x0);
                const clips: { x: number; y: number }[] = [];
                for (let i = 0; i < 6; i += 1) {
                  const at = 48 + i * 8;
                  // Use the actual public frame filter, not an assumed camera centre
                  // after platform window decoration/resizing. Quantise exactly as S-1.
                  const x = Math.round((camera.x0 + (root.clientWidth * 0.4 + i * 32) / zoom) * 32);
                  const y = Math.round((camera.y0 + (root.clientHeight * 0.72) / zoom) * 32);
                  view.setUint16(at, x, true);
                  view.setUint16(at + 2, y, true);
                  clips.push({ x: (x / 32 - camera.x0) * zoom, y: (y / 32 - camera.y0) * zoom });
                  view.setInt8(at + 4, 0);
                  view.setUint8(at + 5, 0);
                  view.setUint8(at + 6, mode === 0 ? 1 : ([1, 1, 2, 2, 0, 9][i] ?? 0));
                  view.setUint8(
                    at + 7,
                    mode === 2 ? 0 : mode === 1 && (i === 0 || i === 2) ? 0 : 2,
                  );
                }
                handler?.call(this, new MessageEvent("message", { data: { ...data, buf } }));
                root.dataset.fixtureClips = JSON.stringify(clips);
                root.dataset.fixtureCamera = JSON.stringify({ ...camera, zoom });
                root.setAttribute("data-render-fixture", String(mode));
              };
            }
            original.call(this, message, Array.isArray(transfer) ? { transfer } : transfer);
          };
        });
        const canvas = window.locator("#root canvas");
        const bounds = await canvas.boundingBox();
        if (bounds === null) throw new Error("missing playfield");
        const images = async (): Promise<Buffer[]> => {
          const out: Buffer[] = [];
          const clips = JSON.parse(
            (await window.locator("#root").getAttribute("data-fixture-clips")) ?? "[]",
          ) as { x: number; y: number }[];
          expect(clips).toHaveLength(6);
          for (let i = 0; i < 6; i += 1)
            out.push(
              await window.screenshot({
                clip: {
                  x: Math.floor(bounds.x + (clips[i]?.x ?? 0)) - 1,
                  y: Math.floor(bounds.y + (clips[i]?.y ?? 0)) - 1,
                  width: 3,
                  height: 3,
                },
              }),
            );
          return out;
        };
        await expect(window.locator("#root")).toHaveAttribute("data-render-fixture", "0");
        const camera = JSON.parse(
          (await window.locator("#root").getAttribute("data-fixture-camera")) ?? "{}",
        ) as { zoom: number };
        expect(camera.zoom).toBeCloseTo(22);
        console.log("actual terminal camera", camera);
        // The marker means CPU delivery, not GPU presentation. Let the Pixi ticker draw
        // the empty reference, then wait for the actual pixel result after each change.
        await window.evaluate(
          () =>
            new Promise<void>((resolve) => {
              requestAnimationFrame(() => {
                requestAnimationFrame(() => {
                  resolve();
                });
              });
            }),
        );
        const empty = await images();
        await window.evaluate(() =>
          globalThis.dispatchEvent(new CustomEvent("terminal-render-fixture", { detail: 1 })),
        );
        await expect(window.locator("#root")).toHaveAttribute("data-render-fixture", "1");
        const mask = async (): Promise<boolean[]> =>
          (await images()).map((image, i) => image.equals(empty[i] ?? Buffer.alloc(0)));
        await expect
          .poll(
            async () => {
              const pixels = await mask();
              console.log("terminal rendered mixed pixel mask", pixels, bounds);
              return pixels;
            },
            { message: "actual rendered passenger visibility" },
          )
          .toEqual([false, true, false, true, false, false]);
        await window.evaluate(() =>
          globalThis.dispatchEvent(new CustomEvent("terminal-render-fixture", { detail: 2 })),
        );
        await expect(window.locator("#root")).toHaveAttribute("data-render-fixture", "2");
        await expect
          .poll(
            async () => {
              const pixels = await mask();
              console.log("terminal rendered reused pixel mask", pixels);
              return pixels;
            },
            { message: "actual rendered pool reuse" },
          )
          .toEqual([false, false, false, false, false, false]);
      }
      // The restarted small terminal on the default 2048² map spans
      // y=1016…1031. Column 1010 is between the spawn and check-in entry.
      const input = window.locator("#console-input");
      const wall = async (mode: "on" | "off"): Promise<void> => {
        await input.fill(`walls 0 1010 1016 1011 1032 ${mode}`);
        await input.press("Enter");
      };
      const checkIn = terminal.getByRole("listitem").filter({ hasText: /Check-in:/ });
      const diagnosis = de ? "Keine durchgehende Fußverbindung." : "No continuous walking route.";
      await wall("on");
      await resume.click();
      await expect(checkIn).toContainText(diagnosis);
      await wall("off");
      await expect(checkIn).not.toContainText(diagnosis);
      await expect(checkIn).not.toContainText(de ? "Weg blockiert" : "Route blocked");
      expect([...pageErrors]).toEqual([]);
    } catch (error) {
      const window = await app.firstWindow();
      await window.screenshot({ path: test.info().outputPath("terminal-failure.png") });
      await test.info().attach("terminal-failure", {
        path: test.info().outputPath("terminal-failure.png"),
        contentType: "image/png",
      });
      throw error;
    } finally {
      await app.close();
    }
  });
}
