import assert from "node:assert/strict";
import { readdir } from "node:fs/promises";

const out = new URL("../out/", import.meta.url);
const entries = await readdir(out, { withFileTypes: true });
const pages = new Set(["index.html", "demo.html", "404.html"]);
const assets = new Set([
  "index.txt",
  "demo.txt",
  "_not-found.html",
  "_not-found.txt",
  "icon.svg",
]);

for (const entry of entries) {
  const { name } = entry;
  if (entry.isFile() && (pages.delete(name) || assets.has(name))) continue;
  if (entry.isDirectory() && name === "_next") continue;
  throw new Error(`Unexpected public export entry: ${name}`);
}
assert.equal(pages.size, 0, `Missing public pages: ${[...pages].join(", ")}`);
console.log("Static export checked: replay pages and assets only.");
