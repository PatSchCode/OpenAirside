#!/usr/bin/env node
// Temporary build-only adapter for the pinned node-gyp release. Remove this
// script and the tar overrides once both consumers support patched tar natively.
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { pathToFileURL } from "node:url";

const ORIGINAL_HASH = "f0a0017fec48692a8eb8922b6eaff8d12f4a4eb1af4e42f23efa3e8797dff2c3";
const PATCHED_HASH = "762e901d9e580e89683d4d779095dca266dfcf381fa9078772ee5a00975e584e";
const ORIGINAL = "              tar.extract({\n                strip: 1,";
const PATCHED =
  "              async (source) => tar.extract({\n                input: source,\n                strip: 1,";

const digest = (source) => createHash("sha256").update(source).digest("hex");

export function adaptInstaller(source) {
  const sha = digest(source);
  if (sha === PATCHED_HASH) return source;
  if (sha !== ORIGINAL_HASH) {
    throw new Error("Unbekannter node-gyp-Installer; tar-Adapter vor dem Paketbau neu prüfen.");
  }
  const patched = source.replace(ORIGINAL, PATCHED);
  if (digest(patched) !== PATCHED_HASH) throw new Error("tar-Adapter: Ergebnis unerwartet.");
  return patched;
}

function readVersion(manifestPath) {
  return JSON.parse(readFileSync(manifestPath, "utf8")).version;
}

export function resolveInstaller(rootRequire = createRequire(import.meta.url)) {
  const builder = createRequire(rootRequire.resolve("electron-builder/package.json"));
  const appBuilder = createRequire(builder.resolve("app-builder-lib/package.json"));
  const rebuild = createRequire(appBuilder.resolve("@electron/rebuild"));
  const gypPath = rebuild.resolve("node-gyp/package.json");
  const gyp = createRequire(gypPath);
  const versions = [
    readVersion(gypPath),
    readVersion(gyp.resolve("tar/package.json")),
    readVersion(appBuilder.resolve("tar/package.json")),
  ];
  if (versions.join("/") !== "12.4.0/8.1.0/8.1.0") {
    throw new Error(`Unerwartete Versionen für node-gyp/tar/tar: ${versions.join("/")}`);
  }
  return gyp.resolve("./lib/install.js");
}

function main() {
  const path = resolveInstaller();
  const original = readFileSync(path, "utf8");
  const patched = adaptInstaller(original);
  if (patched === original) {
    console.log("node-gyp: tar-8-Adapter bereits aktiv.");
  } else {
    writeFileSync(path, patched, "utf8");
    console.log("node-gyp: tar-8-Adapter angewendet.");
  }
}

if (process.argv[1] !== undefined && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
