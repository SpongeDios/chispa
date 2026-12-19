#!/usr/bin/env node
// The single local verification command for Chispa. Run: npm run verify
// Adapted from lazy-worker (MIT, see THIRD_PARTY_NOTICES.md).

import { spawnSync } from "node:child_process";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(fileURLToPath(new URL("..", import.meta.url)));

// The frontend build comes before Rust: `tauri::generate_context!` embeds `dist/`.
const steps = [
  { name: "typecheck", cmd: "npx", args: ["tsc", "--noEmit"] },
  { name: "ui guard", cmd: "node", args: ["scripts/check-ui.mjs"] },
  { name: "layer guard", cmd: "node", args: ["scripts/check-layers.mjs"] },
  { name: "platform guard", cmd: "node", args: ["scripts/check-platform.mjs"] },
  { name: "web tests", cmd: "npm", args: ["run", "test:web"] },
  { name: "frontend build", cmd: "npx", args: ["vite", "build"] },
  { name: "rust clippy", cmd: "cargo", args: ["clippy", "--manifest-path", "src-tauri/Cargo.toml", "--all-targets", "--", "-D", "warnings"] },
  { name: "rust tests", cmd: "cargo", args: ["test", "--manifest-path", "src-tauri/Cargo.toml"] },
];

const summary = [];
for (const step of steps) {
  console.log(`\n==> ${step.name}`);
  const start = Date.now();
  // `npm` and `npx` are .cmd files on Windows, which only a shell runs.
  const res = spawnSync(step.cmd, step.args, { cwd: root, stdio: "inherit", shell: process.platform === "win32" });
  const sec = ((Date.now() - start) / 1000).toFixed(1);
  summary.push({ name: step.name, sec });
  if (res.status !== 0) {
    console.error(`\nverify: FAILED at "${step.name}" (${sec}s)`);
    process.exit(res.status ?? 1);
  }
}

console.log("\n=== Local verify summary ===");
for (const row of summary) console.log(`  ok  ${row.name.padEnd(18)} ${row.sec}s`);
console.log("verify: ok");
