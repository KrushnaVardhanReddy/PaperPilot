import esbuild from "esbuild";
import fs from "fs";
import path from "path";
import { createRequire } from "module";
import process from "process";

const prod = process.argv[2] === "production";
const require = createRequire(import.meta.url);

let hasWasmPkg = false;
try {
  require.resolve("paperpilot-wasm");
  hasWasmPkg = true;
} catch {
  hasWasmPkg = false;
}

const external = [
  "obsidian",
  "electron",
  "@codemirror/autocomplete",
  "@codemirror/collab",
  "@codemirror/commands",
  "@codemirror/language",
  "@codemirror/lint",
  "@codemirror/search",
  "@codemirror/state",
  "@codemirror/view",
  "@lezer/common",
  "@lezer/highlight",
  "@lezer/lr",
  "node:*"
];

const localWasmEntry = path.resolve("../../paperpilot-wasm/pkg/paperpilot_wasm.js");
const hasLocalWasm = fs.existsSync(localWasmEntry);

if (!hasWasmPkg && !hasLocalWasm) {
  external.push("paperpilot-wasm");
}

const context = await esbuild.context({
  entryPoints: ["src/main.ts"],
  bundle: true,
  external,
  alias: !hasWasmPkg && hasLocalWasm ? { "paperpilot-wasm": localWasmEntry } : undefined,
  loader: {
    ".wasm": "binary"
  },
  format: "cjs",
  target: "es2020",
  logLevel: "info",
  sourcemap: prod ? false : "inline",
  treeShaking: true,
  outfile: "main.js"
});

if (prod) {
  await context.rebuild();
  process.exit(0);
} else {
  await context.watch();
}
