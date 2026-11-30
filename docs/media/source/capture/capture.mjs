// Captures the app screens the intro video and the README stills are made of.
// Needs the dev server from `vite.config.mjs` running (port 5237 by default).
//   node capture/capture.mjs            -> build/shots/*.png + build/shots/boxes.json
// Every screen is 1600x1000 CSS px at 2x, English UI: the video's in the dark
// theme (with the boxes), the README stills' in the light one (`*-light.png`).
// MEDIA_LANG=es: the Spanish UI and sample data (serve with `npm run serve:es`),
// into build/shots-es.
import { spawnSync } from "node:child_process";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { launch } from "../lib/browser.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const ES = process.env.MEDIA_LANG === "es";
/** A text of the app, in the captures' language. */
const T = (en, es) => (ES ? es : en);
const out = resolve(here, ES ? "../build/shots-es" : "../build/shots");
mkdirSync(out, { recursive: true });
const base = `http://localhost:${process.env.PORT ?? 5237}/`;
const W = 1600;
const H = 1000;

const browser = await launch();
const boxes = {};

/** A fresh page (fresh sample data) at `hash`, optionally in another theme. */
async function open(hash, { theme = "dark", panel = null, query = "" } = {}) {
  const context = await browser.newContext({
    viewport: { width: W, height: H },
    deviceScaleFactor: 2,
    reducedMotion: "reduce",
  });
  await context.addInitScript((panelWidth) => {
    try {
      localStorage.clear();
      if (panelWidth) localStorage.setItem("hedy.sidePanel.width", String(panelWidth));
    } catch {
      // Storage may be unavailable; the defaults are fine.
    }
    // No spell-check squiggles and no blinking caret in the pictures.
    const style = document.createElement("style");
    style.textContent = "*{caret-color:transparent!important}";
    document.addEventListener("DOMContentLoaded", () => document.head.append(style));
    new MutationObserver(() => {
      for (const el of document.querySelectorAll("textarea,input,[contenteditable]")) el.spellcheck = false;
    }).observe(document, { subtree: true, childList: true });
  }, panel);
  const page = await context.newPage();
  page.on("pageerror", (e) => console.warn("page error:", e.message));
  await page.goto(`${base}?lang=${ES ? "es" : "en"}&theme=${theme}${query}${hash}`);
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(1200);
  return page;
}

/** Saves the page as `name.png`, with the pointer parked where it hovers nothing. */
async function shot(page, name) {
  await page.mouse.move(W / 2, 4);
  await page.waitForTimeout(350);
  // In two halves, stacked with ffmpeg: a full 2x capture of some dialogs
  // (the Ctrl+P palette) crashes the headless renderer, halves never do.
  const half = H / 2;
  const parts = [0, 1].map((i) => `${out}/.${name}.${i}.png`);
  for (const [i, path] of parts.entries()) {
    await page.screenshot({ path, clip: { x: 0, y: i * half, width: W, height: half } });
  }
  const ff = spawnSync("ffmpeg", ["-v", "error", "-y", "-i", parts[0], "-i", parts[1], "-filter_complex", "vstack", `${out}/${name}.png`]);
  if (ff.status !== 0) throw new Error(`ffmpeg vstack failed: ${ff.stderr}`);
  for (const path of parts) rmSync(path);
  console.log("shot", name);
}

/** Records the CSS-px box of the first match, for the camera and the pointer. */
async function box(page, name, locator) {
  const b = await locator
    .first()
    .boundingBox({ timeout: 3000 })
    .catch(() => null);
  if (!b) {
    console.warn(`no box for ${name}`);
    return;
  }
  boxes[name] = { x: Math.round(b.x), y: Math.round(b.y), w: Math.round(b.width), h: Math.round(b.height) };
}

const text = (page, t) => page.getByText(t);

/** The box of the nearest ancestor of `t`'s text that is at least `minHeight` tall (a card, a row). */
async function boxUp(page, name, t, minHeight) {
  const b = await text(page, t)
    .first()
    .evaluate((el, min) => {
      let node = el;
      while (node.parentElement && node.getBoundingClientRect().height < min) node = node.parentElement;
      const r = node.getBoundingClientRect();
      return { x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.width), h: Math.round(r.height) };
    }, minHeight)
    .catch(() => null);
  if (b) boxes[name] = b;
  else console.warn(`no box for ${name}`);
}

/** Each screen, in both themes; boxes only from the dark pass (the video's). */
for (const theme of ["dark", "light"]) {
  const dark = theme === "dark";
  const name = (n) => (dark ? n : `${n}-light`);
  const mark = dark ? box : async () => {};

  // Home: what needs you across projects, and the plans of every account.
  {
    const page = await open("", { theme });
    await mark(page, "home.plans", page.getByText(T("Your plans", "Tus planes")).locator("xpath=../.."));
    await mark(page, "home.list", page.getByText(T("Send WhatsApp reminders before each appointment", "Agrega recordatorios por WhatsApp antes de cada cita")).first().locator("xpath=../../.."));
    await shot(page, name("home"));
    await page.context().close();
  }

  // Accounts: several accounts per provider, and adding one by API key.
  {
    const page = await open("#accounts", { theme });
    if (dark) {
      await shot(page, "accounts");
    }
    await page.getByRole("button", { name: T("+ Add account", "+ Agregar cuenta") }).click();
    await page.waitForTimeout(500);
    await page.getByText(T("With an API key", "Con una API key"), { exact: true }).click();
    await page.waitForTimeout(600);
    await mark(page, "accounts.dialog", page.locator("[role=dialog]").first());
    await shot(page, name("accounts-add"));
    await page.context().close();
  }

  // A limit: Hedy waits with that account, or you hand the task to another one.
  if (dark) {
    const page = await open("#p=%2Fcode%2Fhedy&t=s3", { theme });
    await box(page, "limit.card", page.getByText(T("Claude personal hit its limit", "Claude personal llegó a su límite")).first().locator("xpath=../.."));
    await box(page, "limit.hand", page.getByRole("button", { name: T("Hand the task to Kimi", "Pasar la tarea a Kimi") }));
    await shot(page, "limit");
    await page.context().close();
  }

  // A task that plans first: the plan card (a README still).
  if (!dark) {
    const page = await open("#p=%2Fcode%2Fhedy&t=s1", { theme });
    const approve = page.locator(".btn--primary", { hasText: T("Approve plan", "Aprobar plan") });
    await mark(page, "plan.card", approve.locator("xpath=ancestor::*[contains(@class,'card')][1]"));
    await mark(page, "plan.approve", approve);
    await shot(page, name("plan"));
    await page.context().close();
  }

  // Review: the changes, checked against the written rules, accepted and merged.
  {
    const page = await open("#p=%2Fcode%2Fhedy&t=s5", { theme, panel: 860 });
    const rules = page.getByRole("button", { name: T("Check against your rules", "Comprobar con tus reglas") });
    await mark(page, "review.rules", rules);
    if (dark) await shot(page, "changes");
    await rules.click();
    await page.waitForTimeout(2500);
    await mark(page, "review.verdict", page.getByText(T(/goes against your rules/, /siguen? tus reglas|va contra tus reglas/)).first().locator("xpath=../.."));
    await mark(page, "review.accept", page.getByRole("button", { name: T(/Accept changes/, /Aceptar cambios/) }));
    await shot(page, name("rules"));
    if (dark) {
      await page.getByRole("button", { name: T(/Accept changes/, /Aceptar cambios/) }).click();
      await page.waitForTimeout(700);
      const merge = page.getByRole("button", { name: T("Accept and merge", "Aceptar y unir") });
      await box(page, "review.merge", merge);
      await box(page, "review.message", page.locator("[role=dialog] textarea").first());
      await shot(page, "accept");
      await merge.click();
      await page.waitForTimeout(2500);
      await box(page, "review.merged", page.getByText(T("Merged into main", /Integrada en main|Unida a main/)).first());
      await shot(page, "merged");
    }
    await page.context().close();
  }

  // Memory: the project's notes (with a contradiction to settle) and its skills.
  {
    const page = await open("#m=%2Fcode%2Fhedy", { theme });
    await mark(page, "memory.conflict", page.getByText(T("These two notes contradict each other", "Estas dos notas se contradicen")).locator("xpath=.."));
    await shot(page, name("memory"));
    await page.context().close();
  }
  if (dark) {
    const page = await open("#m=%2Fcode%2Fhedy&skills", { theme });
    await box(page, "skills.approve", page.getByRole("button", { name: T("Approve", "Aprobar"), exact: true }).first());
    await box(page, "skills.card", page.getByText(T("add-endpoint", "agregar-endpoint"), { exact: true }).first().locator("xpath=../.."));
    await shot(page, "skills");
    await page.context().close();
  }

  // A flow: a task several roles take in turn, waiting for your approval, and the flow itself.
  {
    const page = await open("#p=%2Fcode%2Ftienda&t=f1", { theme });
    await mark(page, "flow.strip", page.getByText(T("Payments with review", "Pago con revisión")).first().locator("xpath=../.."));
    await mark(page, "flow.approval", page.getByText(T("Your approval", "Tu aprobación"), { exact: true }).locator("xpath=.."));
    await mark(page, "flow.approve", page.getByRole("button", { name: T(/^Approve/, /^Aprobar/) }).first());
    await shot(page, name("flow"));
    await page.context().close();
  }
  {
    const page = await open("#pf=%2Fcode%2Ftienda", { theme });
    await shot(page, name("flows"));
    await page.context().close();
  }

  // The terminal panel (Ctrl+J), searching its output (Ctrl+F).
  if (!dark) {
    const page = await open("#p=%2Fcode%2Fhedy&t=s5", { theme });
    await page.keyboard.press("Control+j");
    await page.waitForTimeout(1200);
    await page.locator(".xterm, [class*=terminal] canvas, [class*=terminal]").last().click({ position: { x: 300, y: 120 } }).catch(() => {});
    await page.keyboard.press("Control+f");
    await page.waitForTimeout(300);
    await page.keyboard.type("warning");
    await page.waitForTimeout(600);
    await shot(page, name("terminal"));
    await page.context().close();
  }
}

writeFileSync(`${out}/boxes.json`, JSON.stringify(boxes, null, 1));
await browser.close();
console.log("boxes", boxes);
