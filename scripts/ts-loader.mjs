// Lets `node --test` run pure TypeScript modules under src/ that use extensionless relative imports (Bundler
// resolution). Adapted from lazy-worker (MIT, see THIRD_PARTY_NOTICES.md).
import { existsSync } from "node:fs";
import { registerHooks } from "node:module";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

// `src/bridge/preview` reads `location.search` when it loads.
if (!("location" in globalThis)) {
  Object.defineProperty(globalThis, "location", { value: { search: "" }, configurable: true });
}

registerHooks({
  resolve(specifier, context, nextResolve) {
    if ((specifier.startsWith("./") || specifier.startsWith("../")) && !/\.[a-z0-9]+$/i.test(specifier) && context.parentURL?.startsWith("file:")) {
      const base = resolve(dirname(fileURLToPath(context.parentURL)), specifier);
      if (existsSync(`${base}.ts`)) return { url: pathToFileURL(`${base}.ts`).href, shortCircuit: true };
      if (existsSync(resolve(base, "index.ts"))) return { url: pathToFileURL(resolve(base, "index.ts")).href, shortCircuit: true };
    }
    return nextResolve(specifier, context);
  },
});
