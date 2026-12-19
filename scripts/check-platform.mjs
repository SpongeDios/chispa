// Fails when system-specific code appears outside src-tauri/src/platform/.
// scripts/platform-leaks.allow holds "path:count" lines (matching lines per file). A file's count may only fall. A file
// that is not listed must have none. Run with --write to rewrite the allowlist after a step shrinks it.
// A Node port of lazy-worker's check-platform-leaks.sh (MIT, see THIRD_PARTY_NOTICES.md), so it runs on Windows.
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, relative, sep } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
const allowFile = join(root, "scripts", "platform-leaks.allow");
const PATTERNS = [
  "cfg(target_os", "cfg(unix)", "cfg(not(unix))", "cfg(windows)", "cfg(not(windows))", "std::os::unix", "std::os::windows",
  "windows::", "windows_sys::", "keyring::", "winreg", "open::", "\"C:\\\\", "cmd.exe", "powershell",
];

const rust = dir => readdirSync(dir, { withFileTypes: true }).flatMap(entry => {
  const path = join(dir, entry.name);
  if (entry.isDirectory()) return ["target", "gen"].includes(entry.name) && dir.endsWith("src-tauri") ? [] : rust(path);
  return entry.name.endsWith(".rs") ? [path] : [];
});

const counts = new Map();
for (const file of rust(join(root, "src-tauri")).sort()) {
  const name = relative(root, file).split(sep).join("/");
  if (name.startsWith("src-tauri/src/platform/") || name === "src-tauri/build.rs") continue;
  const n = readFileSync(file, "utf8").split("\n").filter(line => !line.includes("windows_subsystem") && PATTERNS.some(p => line.includes(p))).length;
  if (n > 0) counts.set(name, n);
}

if (process.argv.includes("--write")) {
  writeFileSync(allowFile, [...counts].map(([file, n]) => `${file}:${n}\n`).join(""));
  console.log(`Wrote ${relative(root, allowFile)}`);
  process.exit(0);
}

const allowed = new Map(
  (existsSync(allowFile) ? readFileSync(allowFile, "utf8") : "").split("\n").filter(Boolean).map(line => {
    const at = line.lastIndexOf(":");
    return [line.slice(0, at), Number(line.slice(at + 1))];
  }),
);
let total = 0;
let fail = false;
for (const [file, n] of counts) {
  total += n;
  const limit = allowed.get(file) ?? 0;
  console.log(`${String(n).padStart(6)}  ${file} (allowed ${limit})`);
  if (n > limit) {
    console.error(`ERROR: ${file} has ${n} system-specific lines, ${limit} allowed. Put the code under src-tauri/src/platform/.`);
    fail = true;
  }
}
console.log(`Total: ${total} system-specific lines outside src-tauri/src/platform/`);
process.exit(fail ? 1 : 0);
