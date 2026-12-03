import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { adaptInstaller, resolveInstaller } from "./prepare-node-gyp-tar8.mjs";

describe("der tar-8-Adapter für den Paketbau", () => {
  const installed = () => readFileSync(resolveInstaller(), "utf8");

  it("verwendet für eingehende Header-Streams die tar-8-API und bleibt idempotent", () => {
    // Der Test funktioniert sowohl mit frischer als auch mit vorbereiteter Installation.
    const original = installed().replace(
      "              async (source) => tar.extract({\n                input: source,\n",
      "              tar.extract({\n",
    );
    const patched = adaptInstaller(original);
    expect(patched).not.toBe(original);
    expect(patched).toContain("async (source) => tar.extract({\n                input: source,");
    expect(adaptInstaller(patched)).toBe(patched);
  });

  it("weigert sich bei geändertem Fremdcode, statt eine ähnliche Stelle zu ersetzen", () => {
    expect(() => adaptInstaller(installed() + "\n// abweichende Quelle\n")).toThrow(
      "Unbekannter node-gyp-Installer",
    );
  });
});
