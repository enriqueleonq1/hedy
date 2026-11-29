<div align="center">

<img src="app/src-tauri/icons/logo.png" width="96" alt="Blob, Hedy's mascot">

# Hedy

**Your coding AIs and your accounts, in one place.**

Claude Code, Codex, Gemini CLI, Kimi Code and Antigravity, plus DeepSeek, GLM, Kimi and Gemini
by API key. As many accounts as you have, without mixing them up.

[![License: MIT](https://img.shields.io/badge/license-MIT-7c5cff)](LICENSE)
![Platform](https://img.shields.io/badge/platform-Linux-555)
[![Release](https://img.shields.io/github/v/release/enriqueleonq1/hedy?color=7c5cff&label=release)](https://github.com/enriqueleonq1/hedy/releases)
[![Docs](https://img.shields.io/badge/docs-English%20%C2%B7%20Espa%C3%B1ol-7c5cff)](https://enriqueleonq1.github.io/hedy/)

<a href="docs/media/hedy-intro.mp4">
  <img src="docs/media/hedy-intro.gif" width="860" alt="Hedy in a minute: every AI in one app, a limit handed to another AI, tasks in parallel, review and merge">
</a>

<sub>Click the preview for the full video (68 s).</sub>

</div>

---

I had a work subscription, a personal one, and three terminals open at any given time. More than
once I asked the wrong account to do the wrong job, or hit a limit halfway through something and
had to work out where I'd left it. Hedy is what I built to stop doing that.

It doesn't replace the CLIs. It runs the official ones, unmodified, each with the account you
picked for that project, and gives you one place to start tasks, follow them, review what they
changed and accept it: a desktop app and a `hedy` command that share the same data.

## What it does

**Accounts and providers**
- Several accounts per provider, each in the CLI's own folder. Each project knows which account
  it uses; a protected project only ever uses its own.
- Plan usage for every account, the same numbers `/usage` gives you. When a limit hits, Hedy says
  so and offers to wait, hand the task to another AI, or use an API key. It never switches
  accounts on its own.
- API keys for DeepSeek, GLM (pay as you go or the Coding Plan), Kimi and Gemini, checked when you
  save them. An account can be limited to working only while a VPN is on.

**Tasks that can't break your folder**
- Every task works in its own git worktree, so several can run at once. Your folder is untouched
  until you accept.
- Each project has a way of working: start right away, or plan first and wait for your OK, then
  run the tests in a sandbox (bubblewrap) after each turn.
- Permission modes as in Claude Code: Manual, Accept edits or Automatic. Risky commands and
  anything outside the task's copy still ask. You choose which files the AI never reads.

**Review, then accept**
- The changes as a diff with line comments you send back to the AI in one message.
- "Check against your rules": the lines a change adds are compared with your written rules, and
  each conflict is flagged with the note it breaks. It only warns.
- Accept merges into your branch with a commit message already written (or keep it on its branch
  for a PR). Your git, your hooks, your credentials.

**Memory and skills you approve**
- Agents propose notes ("prices are stored in USD") and step-by-step skills; nothing is used until
  you approve it. Hedy points out notes that contradict each other.
- Ask your memory a question and get an answer that cites each note it used.

**Several AIs on one task**
- Flows: an architect plans, a programmer implements, the tests gate it, a reviewer gives a
  verdict, and you approve. Drawn on a canvas, editable, with a cap on how many times a step can
  send work back.

**The terminal**
- `hedy do "<request>"` runs a task and follows it live: Enter approves the plan, typing steers it,
  Shift+Tab changes the permission mode, and each permission shows what it would change.
- `hedy task show|diff|accept|discard|say|prune` by short id, `--json` (NDJSON events) and real exit
  codes for scripts. `hedy doctor` checks your CLIs, accounts and keys.
- The app has a terminal panel too, with search, clickable links and sessions that survive a reload.

**Across computers and people**
- Personal sync of notes, skills, templates and themes through a private git repo of yours,
  encrypted on each PC ([docs/sync.md](docs/sync.md)).
- Team memory: shared decisions and rules every agent in the team's projects follows, with
  invites and review by admins ([docs/team.md](docs/team.md)).

<table>
  <tr>
    <td><img src="docs/media/home.png" alt="Home: what needs you across projects, and the plans of every account"></td>
    <td><img src="docs/media/plan.png" alt="A task's plan card: what the AI assumes and what it will change, waiting for your OK"></td>
  </tr>
  <tr>
    <td><img src="docs/media/review.png" alt="A task's changes, checked against the project's written rules"></td>
    <td><img src="docs/media/memory.png" alt="Memory: a project's notes, with two that contradict each other"></td>
  </tr>
  <tr>
    <td><img src="docs/media/flows.png" alt="Flows: architect, programmer, tests, reviewer and your approval on a canvas"></td>
    <td><img src="docs/media/accounts.png" alt="Adding an account by API key: Gemini, Kimi, DeepSeek or GLM"></td>
  </tr>
  <tr>
    <td><img src="docs/media/terminal.png" alt="The terminal panel, searching its output"></td>
    <td><img src="docs/media/flow-dark.png" alt="A task following a flow, waiting for your approval (dark theme)"></td>
  </tr>
</table>

## Privacy and rules

These are enforced in code, not just written down:

1. **Everything is local.** No server, no telemetry, no account with us.
2. **Hedy never reads, copies or stores your session tokens.** Each subscription account lives in
   the CLI's own folder (`CLAUDE_CONFIG_DIR`, `CODEX_HOME`, `GEMINI_CLI_HOME`, `KIMI_CODE_HOME`)
   and you log in through the CLI's official flow. Hedy only picks the folder when it launches it.
3. **Official binaries, unmodified.**
4. **No silent account switching** when a limit hits.
5. **API keys go to your system keyring**, never to a file.
6. **Memory notes and skills are approved by you.** Agents only read approved ones and only propose.
7. Files Hedy writes inside a repo are listed in `.git/info/exclude`.

## Install

Hedy is Linux-only for now. You'll need the CLIs you want to use already installed (`claude`,
`codex`, `gemini`…) and `git`; `gh` is optional, for pull requests.

Each [release](https://github.com/enriqueleonq1/hedy/releases) has:

- `Hedy_*_amd64.deb` for Debian, Ubuntu 22.04+ and Linux Mint 21+: `sudo apt install ./Hedy_*_amd64.deb`
- `Hedy_*.AppImage` for anywhere else: `chmod +x Hedy_*.AppImage` and open it
- an Arch package (`hedy-*.pkg.tar.zst`): `sudo pacman -U hedy-*.pkg.tar.zst`, app and command
- `hedy-cli-*-x86_64-linux.tar.gz`, the `hedy` command on its own: put it on your `PATH`
  (`~/.local/bin` works). The `.deb` and the AppImage include the app only.

From source (Rust as pinned in `rust-toolchain.toml`, Node 20+ and the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)):

```sh
cargo install --path crates/hedy-cli    # the hedy command
cd app && npm ci && npm run tauri build  # the desktop app
# or, on Arch: cd packaging/arch && makepkg -si
```

## Quick start in the terminal

The app walks you through adding accounts the first time. From the terminal:

```console
$ hedy account add "Claude work" --claude --default-folder   # the login you already have in ~/.claude
$ hedy account add "Claude personal" --claude                # its own folder; opens the official login
$ hedy account add GLM --api glm                             # asks for the key, saves it in the keyring
✔ Account created
✔ API key saved in the system keyring.
✔ GLM accepts the key.

$ cd ~/code/tienda && hedy use glm
$ hedy do "Add discount codes to the cart"
▶ GLM
  read cart.py
Plan
1. Add a CODES table and an optional code to total() in cart.py.
2. Test a known and an unknown code in test_cart.py.
  → plan approved
  ? GLM wants to edit cart.py
    - def total(items):
    …
    + def total(items, code=None):
    …
  [y] yes · [N] no · [t] all in this task › Shift+Tab: mode manual
  …
✓ tests  python3 -m unittest discover -q
■ Done: 2 files changed.
[d] diff · [a] accept · [c] go on · [Q] quit ›

$ hedy task accept
✔ Accepted: «Add discount codes to the cart» is on main (a3e8af3). Its copy and branch were removed.
```

A few more: `hedy tasks` (what's running and what needs you), `hedy review --staged` (your
changes against your rules), `hedy flow run <flow> "<request>"`, `hedy memory ask "<question>"`,
`hedy usage --short` (one line for your prompt), `hedy run` (the plain CLI with the project's
account) and `hedy doctor`. `hedy --help` lists the rest.

## How it works

- **Official CLIs as engines.** Claude Code over `claude -p` stream-json, Codex over
  `codex app-server` (JSON-RPC), and Gemini CLI, Kimi Code and Antigravity over ACP. Hedy only
  chooses the account folder and strips the variables that would change account or billing.
- **API-key agent.** DeepSeek, GLM, Kimi and Gemini keys drive Hedy's own small agent (read,
  search, edit, run), with the same permission cards and blocked files as the CLIs.
- **Hexagonal Rust core.** `domain/` is pure, `application/` holds the use cases behind ports,
  `adapters/` talk to git, the CLIs, SQLite and the keyring. The Tauri app (React 19) and the
  `hedy` command are two ways into the same core.

The details, including what was verified about each CLI and why, are in
[`docs/decisions.md`](docs/decisions.md). What changed in each version is in
[`CHANGELOG.md`](CHANGELOG.md).

## Development

```sh
cargo test && cargo clippy --all-targets -- -D warnings
cd app && npm install
npm run dev          # the UI in a browser, with sample data
npm run tauri dev    # the real app
```

The documentation site lives in [`site/`](site/) (Starlight, English and Spanish):
`cd site && npm install && npm run dev`. Its command reference is generated from `hedy --help`;
after changing a command, run `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`.

[`CLAUDE.md`](CLAUDE.md) has the conventions. The video and the screenshots are rebuilt from the
app's sample data with [`docs/media/source`](docs/media/source/README.md). Issues and pull requests
are welcome; for something big, open an issue first.

## Why "Hedy"

After [Hedy Lamarr](https://en.wikipedia.org/wiki/Hedy_Lamarr), who co-invented frequency hopping:
jumping between channels without losing the signal. Seemed fitting.

## License

[MIT](LICENSE)
