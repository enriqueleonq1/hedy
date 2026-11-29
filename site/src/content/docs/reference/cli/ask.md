---
title: "hedy ask"
description: "Ask a quick question from the terminal; it also shows in Hedy → Conversations"
sidebar:
  order: 4
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Ask a quick question from the terminal; it also shows in Hedy → Conversations

```sh
hedy ask [OPTIONS] [QUESTION]...
```

**Arguments**

- `[QUESTION]...`: The question (words are joined with spaces); with "-", or none and a pipe, it is read from stdin.

**Options**

- `-a, --account <ACCOUNT>`: Account to use (by default, the default one; Hedy never picks another).
- `-m, --model <MODEL>`: Model, e.g. fable, opus, sonnet or haiku with Claude.
- `-r, --research`: Research (on the web too) and cite the sources, instead of just answering.
- `-c, --continue <ID>`: Follow up on the most recent conversation, or on --continue=&lt;ID>.
- `--json`: When done, print the answer as JSON (id, title, account, answer).

```text
Examples:
  hedy ask "what does this regex do: ^\d{3}$"
  git diff | hedy ask -m sonnet
  hedy ask -c "and in Python?"
  hedy ask --json "summarize this error" > answer.json
```

