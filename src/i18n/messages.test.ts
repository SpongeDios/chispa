import { strict as assert } from "node:assert";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { messages } from "./messages";

test("both languages have the same words, none empty", () => {
  assert.deepEqual(Object.keys(messages.en).sort(), Object.keys(messages.es).sort());
  for (const [language, words] of Object.entries(messages)) {
    for (const [key, text] of Object.entries(words)) assert.ok(text.trim(), `${language}.${key} is empty`);
  }
});

test("one behavior uses one word", () => {
  // Iniciar sesión / Cerrar sesión, never these.
  const banned = [/\blogue/i, /\bdeslogue/i, /\bsign in\b/i, /\bsign out\b/i, /\blogin\b/i];
  for (const [language, words] of Object.entries(messages)) {
    for (const [key, text] of Object.entries(words)) {
      // `{login}` is a slot, not a word the person reads.
      const read = text.replace(/\{\w+\}/g, "");
      for (const word of banned) assert.doesNotMatch(read, word, `${language}.${key}: "${text}"`);
    }
  }
});

test("every error code that Rust can answer has words", () => {
  const rust = fileURLToPath(new URL("../../src-tauri/src", import.meta.url));
  const files = (dir: string): string[] =>
    readdirSync(dir, { withFileTypes: true }).flatMap(entry => (entry.isDirectory() ? files(join(dir, entry.name)) : entry.name.endsWith(".rs") ? [join(dir, entry.name)] : []));
  const codes = new Set<string>();
  for (const file of files(rust)) {
    const text = readFileSync(file, "utf8");
    for (const match of text.matchAll(/Err\("(\w+)"\)|map_err\(\|_\| "(\w+)"\)|: Code = "(\w+)"/g)) codes.add(match[1] ?? match[2] ?? match[3]);
  }
  assert.ok(codes.size > 0);
  for (const code of codes) assert.ok(code in messages.es, `the code "${code}" has no message in src/i18n/messages.ts`);
});
