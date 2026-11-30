// Copies the intro videos and their posters from docs/media (their only copy
// in the repo) into public/media before a build or the dev server.
import { copyFileSync, existsSync, mkdirSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const from = resolve(here, "../../docs/media");
const to = resolve(here, "../public/media");
for (const lang of ["", "es"]) {
  mkdirSync(resolve(to, lang), { recursive: true });
  for (const name of ["hedy-intro.mp4", "poster.png"]) {
    const source = resolve(from, lang, name);
    if (existsSync(source)) copyFileSync(source, resolve(to, lang, name));
    else console.warn(`media: no ${lang ? `${lang}/` : ""}${name}`);
  }
}
