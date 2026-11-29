---
title: "hedy skills"
description: "Learned skills: procedures your AIs propose and you approve"
sidebar:
  order: 12
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Learned skills: procedures your AIs propose and you approve

```sh
hedy skills [OPTIONS] [COMMAND]
```

**Subcommands**

- [`list`](#hedy-skills-list): List the approved skills and the proposals (default)
- [`show`](#hedy-skills-show): Show a whole skill and its proposed updates
- [`approve`](#hedy-skills-approve): Approve a proposal and make it available to your AIs inside Hedy
- [`reject`](#hedy-skills-reject): Reject a proposal: it is deleted and nothing else changes
- [`remove`](#hedy-skills-remove): Delete a skill and the files Hedy wrote for it
- [`import`](#hedy-skills-import): Import skills from SKILL.md files: first shows what goes in and what does not, and why
- [`try`](#hedy-skills-try): Try a skill on real tasks: each twice, with and without it, in separate copies; spends tokens
- [`check`](#hedy-skills-check): Does it help or get in the way? What Hedy measures of an approved skill and what the AI sees against your notes
- [`export`](#hedy-skills-export): Export the approved skills as SKILL.md files, the format every CLI reads; never replaces a file

## hedy skills list

List the approved skills and the proposals (default)

```sh
hedy skills list [OPTIONS]
```

## hedy skills show

Show a whole skill and its proposed updates

```sh
hedy skills show [OPTIONS] <NAME>
```

**Arguments**

- `<NAME>`: Name of the skill (see `hedy skills list`).

## hedy skills approve

Approve a proposal and make it available to your AIs inside Hedy

```sh
hedy skills approve [OPTIONS] <ID>
```

**Arguments**

- `<ID>`: Number of the proposal (see `hedy skills list`).

## hedy skills reject

Reject a proposal: it is deleted and nothing else changes

```sh
hedy skills reject [OPTIONS] <ID>
```

**Arguments**

- `<ID>`: Number of the proposal (see `hedy skills list`).

## hedy skills remove

Delete a skill and the files Hedy wrote for it

```sh
hedy skills remove [OPTIONS] <NAME>
```

**Arguments**

- `<NAME>`: Name of the skill.

## hedy skills import

Import skills from SKILL.md files: first shows what goes in and what does not, and why

```sh
hedy skills import [OPTIONS] <PATH>
```

**Arguments**

- `<PATH>`: A SKILL.md, a skill's folder, a folder of skills (such as ~/.claude/skills) or a project.

**Options**

- `--global`: For every project.
- `--replace`: Update your approved skills with the same name.
- `-y, --yes`: Without asking.
- `--review`: Have the AI review each one against your notes, even many (one request per skill).
- `--no-review`: Without the AI's review: only what Hedy measures, spending no tokens.
- `-a, --account <ACCOUNT>`: Account that reviews (by default, the project's).
- `-m, --model <MODEL>`: Model that reviews.

## hedy skills try

Try a skill on real tasks: each twice, with and without it, in separate copies; spends tokens

```sh
hedy skills try [OPTIONS] <NAME>
```

**Arguments**

- `<NAME>`: Name of the skill.

**Options**

- `--task <TASK>`: A test task (up to 3); with none, the AI proposes them.
- `--check <COMMAND>`: Command Hedy runs in each copy to see whether it passes (by default, the project's tests).
- `-y, --yes`: Without asking (only with --task and --check).
- `-a, --account <ACCOUNT>`: Account that proposes the tasks (the tasks use the project's).
- `-m, --model <MODEL>`: Model of the tasks.

## hedy skills check

Does it help or get in the way? What Hedy measures of an approved skill and what the AI sees against your notes

```sh
hedy skills check [OPTIONS] <NAME>
```

**Arguments**

- `<NAME>`: Name of the skill.

**Options**

- `--no-review`: Without the AI's review: only what Hedy measures, spending no tokens.
- `-a, --account <ACCOUNT>`: Account that reviews (by default, the project's).
- `-m, --model <MODEL>`: Model that reviews.

## hedy skills export

Export the approved skills as SKILL.md files, the format every CLI reads; never replaces a file

```sh
hedy skills export [OPTIONS] --to <FOLDER> [NAMES]...
```

**Arguments**

- `[NAMES]...`: The skills to export (all of them when none is given).

**Options**

- `--to <FOLDER>`: Folder to write them in: &lt;folder>/&lt;name>/SKILL.md.

