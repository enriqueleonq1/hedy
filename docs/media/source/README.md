# Intro video and README stills

Source of `docs/media/hedy-intro.mp4`, `hedy-intro.gif`, `poster.png` and the
README stills (`home.png`, `plan.png`, `review.png`, `memory.png`, `flows.png`,
`accounts.png`, `terminal.png`, `flow-dark.png`). The video is an HTML page
(`scene/`) whose `seek(t)` places everything at second `t`; it is rendered frame
by frame with headless Chromium and encoded with ffmpeg. The app screens in it
are real captures of the app with its sample data, and the terminal scene plays
real `hedy do` screens.

## Needs

- `npm install` in `app/` (the dev server and the fonts come from there)
- `npm install` here (only `playwright-core`; it is not added to the app)
- A Chromium: the newest one under `~/.cache/ms-playwright` (the headless shell
  is preferred), or `CHROME=/path/to/chrome`
- `ffmpeg` and ImageMagick (`magick`)
- For the terminal scene only: Rust (it builds `hedy`), `python3` and a system
  keyring

## Re-render

From this folder:

```fish
npm run serve &        # the app's dev server on :5237, sample data in English
npm run capture        # app screens -> build/shots/*.png (+ boxes.json), dark and light
npm run terminal       # optional: records hedy do again -> scene/terminal.js
npm run render         # -> ../hedy-intro.mp4 (68 s, 1920x1080, 30 fps; a few minutes)
npm run poster         # -> ../poster.png (the title card)
npm run gif            # -> ../hedy-intro.gif (beats 1-4, about 18 s)
npm run stills         # -> the README stills (light theme, one dark)
```

In Spanish (for the docs site's Spanish pages: `docs/media/es/`), the same steps
with the Spanish UI and the sample data as written:

```fish
npm run serve:es &     # sample data in Spanish
npm run capture:es     # -> build/shots-es
npm run terminal:es    # optional: -> scene/terminal-es.js
npm run render:es      # -> ../es/hedy-intro.mp4
npm run poster:es      # -> ../es/poster.png
npm run stills:es      # -> ../es/*.png
```

`build/` (captures, browser profile, test frames) is not committed.

Checking a moment without rendering everything:

```fish
node render.mjs --frames 12.5,30,47 --dir build/frames   # PNGs of those seconds
node render.mjs --from 22 --to 31 --out build/review.mp4 # one stretch
```

## The beats

| Seconds | Beat | Screens |
| --- | --- | --- |
| 0–4.6 | Hook: a limit hits, too many terminals; Blob gets dizzy | HTML |
| 4.6–6.6 | Title: Meet Hedy | HTML |
| 6.7–16.9 | Every AI in one app; accounts side by side; API keys; a limit: wait or hand the task to another AI | `home`, `accounts`, `accounts-add`, `limit` |
| 17–22.4 | Tasks in parallel, each in its own copy (the branch graph) | `home` |
| 22.6–30.4 | Checked against your rules, commit message ready, merged | `changes`, `rules`, `accept`, `merged` |
| 30.6–35.6 | A flow: one plans, one codes, one tests | `flows`, `flow` |
| 35.8–42.2 | Memory: notes and skills you approve, contradictions flagged | `memory`, `skills` |
| 42.8–60.6 | The terminal: `hedy do` (plan, a permission with its diff, Shift+Tab, the end menu) and `hedy task accept` | `terminal.js` |
| 61–68 | Outro: local, no telemetry, your logins stay yours; the repo; install | HTML |

## What lives where

- `capture/vite.config.mjs`: the app's dev server plus `sample-en.mjs`, an
  overlay that turns the sample data (task titles, the sample repo's code,
  notes, skills, flows, account names) into English while capturing. The app's
  own sample data is not changed. If a text in the overlay is no longer in the
  source, Vite prints a `sample-en: not found` warning.
- `capture/capture.mjs`: drives the app (the limit card, the rules check, the
  accept → merge flow, Memoria, Flujos, the terminal panel) and saves each
  screen at 2x, plus the boxes of the things the camera and the pointer go to.
- `terminal/record.sh`: runs the real `hedy do` and `hedy task accept` in a
  pty (`drive.py`), in English, on a throwaway repo, against a scripted
  API-key agent (`fake_en.py`) instead of a model, and turns the recording into
  colored frames with their timing (`frames.py` → `scene/terminal.js`).
  Everything lives in a temporary `HEDY_DATA_DIR`.
- `scene/`: the timeline. `scene.js` holds the beats, the camera keys, the
  pointer path and the captions; `blob.js` draws Blob from the same shapes as
  `app/src/components/Mascot`. Open `scene/index.html?t=30` in a browser to see
  a moment, or `?play` to play it (after `npm run capture`).
- `render.mjs`, `gif.mjs`, `capture/stills.mjs`: output.

If the app's layout changes, run `capture` again: the pointer and the
highlights follow `boxes.json`; the camera keys in `scene.js` may need a nudge.
