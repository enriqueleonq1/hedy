---
title: Memory and skills
description: Notes and skills your AIs propose and you approve, how to ask your memory a question, and prompt templates.
---

Hedy keeps a memory for each project: short notes about how the project works, and skills,
step-by-step procedures your AIs can follow. Your AIs read what you approved when a task starts.
They can only propose new notes or skills. Nothing is used until you approve it.

![Memory: a project's notes, with two that contradict each other](../../../assets/memory.png)

## Notes

A note is one fact or rule, such as "Prices are stored in USD". Each note has a kind:

| Kind | Meaning | Example |
|---|---|---|
| Decision | Something you chose | "We use PostgreSQL, not MySQL." |
| Convention | How you write it | "Tests live next to the file, as `*.test.ts`." |
| Rule | Mandatory | "Never edit the generated files in `gen/`." |
| Preference | A taste of yours | "Keep functions short." |

A note belongs to one project, or to all your projects (global). A protected project keeps its
notes to itself and does not read your global notes.

### Write a note yourself

Notes you write are approved at once. Your AIs read them from the next task.

```sh
hedy memory add "Prices are stored in USD"
hedy memory add --kind rule "Never edit the generated files in gen/"
hedy memory add --global --kind preference "Answer in Spanish"
```

Inside a project, a note goes to that project; `--global` makes it apply to every project. In the
app, open **Memory** and choose **+ New note**.

An AI session cannot run `hedy memory add`: only you write approved notes.

### Approve what your AIs propose

While they work, your AIs propose notes they think are worth keeping. Proposals wait in
**Memory → To approve** in the app, or in the terminal:

```sh
hedy memory              # approved notes and proposals, with their numbers
hedy memory approve 12   # approve proposal 12
hedy memory reject 13    # delete proposal 13; nothing else changes
```

When a proposal changes a note with the same topic, approving it replaces that note. The app
shows both versions side by side first. When a proposal is only similar to a note, you choose:
**Replace that one**, **Keep both** or **Discard the proposal**.

### Contradictions and old notes

Hedy points out notes that contradict each other ("These two notes contradict each other"). Keep
the first, keep the second, or mark that **Both are valid**.

Notes that no task has used in more than 60 days go under **To review**, so you can confirm they
are still true.

### Rules also check your changes

Notes of kind rule are what `hedy review` checks a change against. See
[Tasks](/hedy/guides/tasks/) and the [`hedy review` reference](/hedy/reference/cli/review/).

## Ask your memory

Ask a question and get an answer written only from your notes. Each claim cites the notes it
came from.

```sh
hedy memory ask "Which currency do we store prices in?"
```

The answer is followed by each cited note, with where it lives, who wrote it and when. When no
note answers, Hedy says so instead of guessing, and spends no tokens if no note matches at all.

- Inside a project, it reads what that project's AIs read: its notes, your global notes and its
  team's notes.
- `--all` reads all your memory (the default outside a project). `--team <name>` reads only that
  team's notes.
- `--code` looks in the project's code when nothing written answers, names the files, and
  proposes the note that would have answered. The proposal waits for your approval.
- `--json` prints the answer and its sources for scripts.

In the app, use the search box at the top of **Memory**, or **Ask your memory**. When nothing
answers, **Look in the code** does what `--code` does, and **Write it down** adds the note. A
graph beside the answer shows your notes, grouped by project, team and topic, and lights up the
ones it cited.

Every flag is in the [`hedy memory` reference](/hedy/reference/cli/memory/).

## Skills

A skill is a procedure: when to use it, and the steps. For example, "run the end-to-end tests":
build, start the server, run the suite. When an AI finishes a task and has worked out a reusable
procedure, it proposes it as a skill. You approve or reject it, like a note.

```sh
hedy skills                     # approved skills and proposals
hedy skills show run-e2e-tests  # the whole skill and its proposed updates
hedy skills approve 4
hedy skills reject 5
hedy skills remove run-e2e-tests
```

Approved skills stay inside Hedy. Claude Code gets them only in the sessions Hedy starts, as the
`hedy` plugin (`/hedy:<name>`). Codex, Gemini CLI, Kimi Code and Antigravity read them from
`.agents/skills` in each task's folder, kept out of git. Every AI that reads the memory can also
find them through Hedy's tools. Your project and your usual CLIs never see them.

In the app, skills are in **Memory → Skills**, with **+ New skill** to write one yourself.

### Bring skills in and out

```sh
hedy skills import ~/.claude/skills          # a SKILL.md, a skill's folder or a folder of skills
hedy skills import ./skills --global --replace
hedy skills export --to ./exported           # writes <folder>/<name>/SKILL.md
```

`import` first shows what goes in, what does not, and why. Add `--review` to have the AI review
each one against your notes, or `--no-review` to skip it and spend no tokens. `export` never
replaces an existing file.

### Check that a skill helps

```sh
hedy skills check run-e2e-tests
hedy skills try run-e2e-tests --task "Add a test for the checkout page" --check "npm test"
```

- `check` tells you whether a skill helps or gets in the way: what Hedy measures of it, and what
  the AI sees against your notes. `--no-review` keeps it to Hedy's measures, with no tokens.
- `try` runs real tasks twice, with and without the skill, each in its own copy, and compares
  them. It spends tokens. With no `--task`, the AI proposes up to three; with no `--check`, it
  uses the project's tests. `--yes` works only with both `--task` and `--check`.

See the [`hedy skills` reference](/hedy/reference/cli/skills/).

## Prompt templates

A template is a request you repeat. Write `{name}` wherever you want to fill something in when
you use it.

```sh
hedy template add write-tests --text "Write tests for {file}. Cover the edge cases."
hedy template add release-notes --project --text "Draft the release notes since {tag}"
hedy template list
hedy template remove write-tests
```

Templates are global unless you pass `--project`. In the app's chat, type `/` at the start of a
message to pick one. See the [`hedy template` reference](/hedy/reference/cli/template/).

## Across computers and people

Notes, skills and templates can follow you to your other computers, and a team can share notes
that every member's AIs read. See [Sync and teams](/hedy/guides/sync-and-teams/).
