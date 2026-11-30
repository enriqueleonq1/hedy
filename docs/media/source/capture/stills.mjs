// The README stills: crops of the 2x captures, quantized to keep them small.
//   node capture/stills.mjs   (needs ImageMagick's `magick`)
import { spawnSync } from "node:child_process";
import { mkdirSync, statSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
// MEDIA_LANG=es: from the Spanish captures, into docs/media/es.
const ES = process.env.MEDIA_LANG === "es";
const shots = resolve(here, ES ? "../build/shots-es" : "../build/shots");
const media = resolve(here, ES ? "../../es" : "../..");
mkdirSync(media, { recursive: true });

// [output, capture, crop in CSS px of the 1600x1000 capture, output scale]
// Light theme, except the flow task (dark, as the app opens by default).
const STILLS = [
  ["home.png", "home-light", { x: 0, y: 0, w: 1600, h: 620 }, 1.25],
  ["plan.png", "plan-light", { x: 448, y: 8, w: 940, h: 590 }, 1.5],
  ["review.png", "rules-light", { x: 240, y: 0, w: 1360, h: 1000 }, 1.25],
  ["memory.png", "memory-light", { x: 340, y: 8, w: 1160, h: 820 }, 1.25],
  ["flows.png", "flows-light", { x: 262, y: 104, w: 1318, h: 640 }, 1.25],
  ["accounts.png", "accounts-add-light", { x: 494, y: 226, w: 612, h: 549 }, 1.5],
  ["terminal.png", "terminal-light", { x: 240, y: 520, w: 1360, h: 480 }, 1.25],
  ["flow-dark.png", "flow", { x: 448, y: 0, w: 940, h: 1000 }, 1.25],
];

for (const [name, shot, c, scale] of STILLS) {
  const out = resolve(media, name);
  const crop = `${c.w * 2}x${c.h * 2}+${c.x * 2}+${c.y * 2}`;
  const resize = scale === 2 ? [] : ["-resize", `${(scale / 2) * 100}%`];
  const r = spawnSync("magick", [
    resolve(shots, `${shot}.png`),
    "-crop", crop, "+repage",
    ...resize,
    "-strip", "-dither", "None", "-colors", "256",
    "-define", "png:compression-level=9",
    `PNG8:${out}`,
  ]);
  if (r.status !== 0) throw new Error(`magick failed for ${name}: ${r.stderr}`);
  console.log(name, `${Math.round(statSync(out).size / 1024)} KB`);
}
