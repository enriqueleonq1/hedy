---
title: "hedy memory"
description: "Project memory: approved notes and proposals from your AIs"
sidebar:
  order: 11
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Project memory: approved notes and proposals from your AIs

```sh
hedy memory [OPTIONS] [COMMAND]
```

**Subcommands**

- [`list`](#hedy-memory-list): List the approved notes and the proposals, with their topics (default)
- [`add`](#hedy-memory-add): Write a note of your own: it is approved and your AIs read it from the next task
- [`ask`](#hedy-memory-ask): Ask your memory: it answers only from what is written and cites each note
- [`approve`](#hedy-memory-approve): Approve a proposal; when it changes a note with the same topic, it replaces it
- [`reject`](#hedy-memory-reject): Reject a proposal: it is deleted and nothing else changes

## hedy memory list

List the approved notes and the proposals, with their topics (default)

```sh
hedy memory list [OPTIONS]
```

## hedy memory add

Write a note of your own: it is approved and your AIs read it from the next task

```sh
hedy memory add [OPTIONS] <TEXT>...
```

**Arguments**

- `<TEXT>...`: The note's text.

**Options**

- `--kind <KIND>`: What it is: a decision, a convention, a rule or a preference. Possible values: `decision`, `convention`, `rule`, `preference`. Default: `decision`.
- `--project`: For the current project (the default inside one).
- `--global`: For all your projects.

## hedy memory ask

Ask your memory: it answers only from what is written and cites each note

```sh
hedy memory ask [OPTIONS] <QUESTION>...
```

**Arguments**

- `<QUESTION>...`: The question.

**Options**

- `--team <TEAM>`: Only that team's memory (by its name).
- `--all`: All your memory: your notes, your projects' and your teams' (the default outside a project).
- `--code`: Look for it in the project's code and propose the note that would have answered it.
- `-a, --account <ACCOUNT>`: Account that answers (by default, the project's).
- `-m, --model <MODEL>`: Model that answers.
- `--json`: Answer and sources as JSON, for scripts.

## hedy memory approve

Approve a proposal; when it changes a note with the same topic, it replaces it

```sh
hedy memory approve [OPTIONS] <ID>
```

**Arguments**

- `<ID>`: Number of the proposal (see `hedy memory list`).

## hedy memory reject

Reject a proposal: it is deleted and nothing else changes

```sh
hedy memory reject [OPTIONS] <ID>
```

**Arguments**

- `<ID>`: Number of the proposal (see `hedy memory list`).

