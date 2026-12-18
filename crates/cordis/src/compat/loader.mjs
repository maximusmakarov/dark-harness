import path from "node:path";
import fs from "node:fs";
import { pathToFileURL } from "node:url";
const dir = "/Users/maksim/DeepSeekHarnessRust/crates/cordis/src/compat";
export async function resolve(specifier, context, nextResolve) {
  if (specifier.startsWith("@deepseek-ai/")) {
    const base = specifier.slice("@deepseek-ai/".length).split("/")[0];
    const file = path.join(dir, base + ".mjs");
    if (fs.existsSync(file)) return { url: pathToFileURL(file).href, shortCircuit: true };
  }
  return nextResolve(specifier, context);
}
