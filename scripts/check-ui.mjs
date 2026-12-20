// Refuses a piece of the interface built by hand outside the component library (src/ui/ui.ts).
// A view composes `actionButton`, `textField`, `statusLabel`, `emptyState`, `glassPanel`, `codeDisplay`, `chatLine`
// and `countBadge`; it never writes their classes on an element of its own, and never toggles `.hidden` directly
// (use `show` from src/ui/dom.ts). A piece that is missing is added to src/ui/ui.ts first.
// Adapted from lazy-worker (MIT, see THIRD_PARTY_NOTICES.md).
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
const src = join(root, "src");
/** The modules that own the pieces: only they may write their classes. */
const OWNERS = new Set(["ui/ui.ts", "ui/dom.ts"]);
/** The classes that only a builder of src/ui/ui.ts writes. */
const OWNED = [
  "button", "button-primary", "button-quiet", "field", "status", "status-live", "status-warning", "empty-state", "empty-title",
  "empty-note", "glass", "chat-line", "chat-line-mention", "chat-author", "chat-text", "chat-text-action", "badge", "emote",
  "emote-overlay", "emote-stack",
  "mention", "code-display", "count-badge", "button-plain", "send-button", "icon", "app-icon", "screen", "nav-bar", "nav-titles",
  "nav-title", "nav-subtitle", "tab-bar", "tab", "tab-active", "list-group", "list-header", "list-footer", "list-rows", "list-row",
  "list-row-value", "list-row-destructive", "title-bar", "title-bar-title", "window-button", "window-close", "chat-line-context",
  "line-reply", "chat-gif",
];

const sources = (dir = src, base = "") => readdirSync(dir, { withFileTypes: true }).flatMap(entry =>
  entry.isDirectory() ? sources(join(dir, entry.name), `${base}${entry.name}/`) : /\.ts$/.test(entry.name) && !entry.name.endsWith(".test.ts") ? [`${base}${entry.name}`] : []);

const owned = OWNED.join("|");
const RULES = [
  [new RegExp(String.raw`class:\s*[\x60"'][^\x60"']*(?<![\w-])(${owned})(?![\w-])`), "a class of the library; use its builder in src/ui/ui.ts"],
  [new RegExp(String.raw`classList\.(add|toggle)\(\s*["'](${owned})["']`), "a class of the library added by hand; use its builder"],
  [/\.hidden\s*=(?!=)/, "`.hidden` set directly; use `show` from src/ui/dom.ts"],
];

const problems = [];
for (const file of sources().sort()) {
  if (OWNERS.has(file)) continue;
  const lines = readFileSync(join(src, file), "utf8").split("\n");
  lines.forEach((text, index) => {
    for (const [rule, why] of RULES) if (rule.test(text)) problems.push(`src/${file}:${index + 1}: ${why}`);
  });
}
const page = readFileSync(join(root, "index.html"), "utf8");
for (const name of OWNED) if (new RegExp(String.raw`class="[^"]*(?<![\w-])${name}(?![\w-])`).test(page)) problems.push(`index.html: writes the library class "${name}"`);

if (problems.length > 0) {
  console.error(problems.join("\n"));
  console.error(`check-ui: ${problems.length} pieces built outside src/ui/ui.ts.`);
  process.exit(1);
}
console.log("check-ui: ok");
