---
title: "hedy sync"
description: "Your memory, skills, templates and themes, the same on every PC (by default, the status)"
sidebar:
  order: 21
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Your memory, skills, templates and themes, the same on every PC (by default, the status)

```sh
hedy sync [OPTIONS] [COMMAND]
```

**Subcommands**

- [`status`](#hedy-sync-status): Where it syncs, your PCs and the conflicts
- [`setup`](#hedy-sync-setup): Set up sync with an empty private git repo, and show your recovery key
- [`join`](#hedy-sync-join): Add this PC with your recovery key
- [`now`](#hedy-sync-now): Sync now
- [`conflicts`](#hedy-sync-conflicts): Notes and skills edited at once on two PCs
- [`resolve`](#hedy-sync-resolve): Settle a conflict
- [`owner`](#hedy-sync-owner): Your answers about repo owners (or a new one)
- [`project`](#hedy-sync-project): Where the current project's memory lives (or change it)
- [`remove`](#hedy-sync-remove): Remove another PC: it cannot read what you keep from now on
- [`leave`](#hedy-sync-leave): Stop syncing on this PC (your notes stay)

## hedy sync status

Where it syncs, your PCs and the conflicts

```sh
hedy sync status [OPTIONS]
```

## hedy sync setup

Set up sync with an empty private git repo, and show your recovery key

```sh
hedy sync setup [OPTIONS] <URL>
```

**Arguments**

- `<URL>`: The repo's URL (GitHub, GitLab, Bitbucket or your own server).

**Options**

- `--name <NAME>`: This PC's name (by default, the machine's).

## hedy sync join

Add this PC with your recovery key

```sh
hedy sync join [OPTIONS] <URL>
```

**Arguments**

- `<URL>`: The URL of the repo you already use on another PC.

**Options**

- `--name <NAME>`: This PC's name (by default, the machine's).

## hedy sync now

Sync now

```sh
hedy sync now [OPTIONS]
```

## hedy sync conflicts

Notes and skills edited at once on two PCs

```sh
hedy sync conflicts [OPTIONS]
```

## hedy sync resolve

Settle a conflict

```sh
hedy sync resolve [OPTIONS] <--keep|--other> <ID>
```

**Arguments**

- `<ID>`: The number `hedy sync conflicts` shows.

**Options**

- `--keep`: Keep the version in use.
- `--other`: Use the other version.

## hedy sync owner

Your answers about repo owners (or a new one)

```sh
hedy sync owner [OPTIONS] [OWNER]
```

**Arguments**

- `[OWNER]`: The owner with its server, e.g. github.com/empresa-org.

**Options**

- `--mine`: Its memory is yours alone: it syncs.
- `--shared`: It belongs to a group (company, client, community): it stays on this PC.
- `--forget`: Forget the answer: its projects ask again.

## hedy sync project

Where the current project's memory lives (or change it)

```sh
hedy sync project [OPTIONS]
```

**Options**

- `--personal`: Personal: synced to all your PCs.
- `--local`: On this PC only.
- `--shared <OWNER>`: Shared with a group, e.g. github.com/empresa-org.
- `--follow`: From its repo's owner again.

## hedy sync remove

Remove another PC: it cannot read what you keep from now on

```sh
hedy sync remove [OPTIONS] <PC>
```

**Arguments**

- `<PC>`: Its name or its id (`hedy sync` shows them).

**Options**

- `-y, --yes`: Without asking.

## hedy sync leave

Stop syncing on this PC (your notes stay)

```sh
hedy sync leave [OPTIONS]
```

**Options**

- `-y, --yes`: Without asking.

