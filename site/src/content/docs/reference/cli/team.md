---
title: "hedy team"
description: "A team's shared memory, in its own git repo (by default, the status)"
sidebar:
  order: 20
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

A team's shared memory, in its own git repo (by default, the status)

```sh
hedy team [OPTIONS] [COMMAND]
```

**Subcommands**

- [`status`](#hedy-team-status): People, invites and what waits for review
- [`create`](#hedy-team-create): Create a team in an empty private git repo; you are its admin
- [`invite`](#hedy-team-invite): Make a code that works once, for 48 hours
- [`join`](#hedy-team-join): Join a team with an invite (the code is asked, hidden, or read from stdin)
- [`now`](#hedy-team-now): Sync the team now (or see whether you were let in)
- [`link`](#hedy-team-link): The current project's memory becomes the team's
- [`notes`](#hedy-team-notes): The team's notes
- [`add`](#hedy-team-add): Add a team note to the current project
- [`publish`](#hedy-team-publish): Move a note of this PC (`hedy memory` lists them) to the team
- [`review`](#hedy-team-review): The suggestions, or accept or turn one down
- [`role`](#hedy-team-role): Change a person's role (admins)
- [`remove`](#hedy-team-remove): Remove a person from the team (admins), or a PC
- [`rename`](#hedy-team-rename): Rename the team, or a person (admins)
- [`leave`](#hedy-team-leave): Leave the team on this PC

## hedy team status

People, invites and what waits for review

```sh
hedy team status [OPTIONS]
```

## hedy team create

Create a team in an empty private git repo; you are its admin

```sh
hedy team create [OPTIONS] --name <NAME> <URL>
```

**Arguments**

- `<URL>`: The repo's address.

**Options**

- `--name <NAME>`: The team's name.
- `--me <NAME>`: Your name in the team.
- `--pc <PC>`: This PC's name (by default, the machine's).

## hedy team invite

Make a code that works once, for 48 hours

```sh
hedy team invite [OPTIONS]
```

**Options**

- `--admin`: The person joins as an admin.
- `--mine`: For another PC of yours.
- `--cancel <NUMBER>`: Cancel the invite with that number.

## hedy team join

Join a team with an invite (the code is asked, hidden, or read from stdin)

```sh
hedy team join [OPTIONS] <URL>
```

**Arguments**

- `<URL>`: The team repo's address.

**Options**

- `--me <NAME>`: Your name in the team.
- `--pc <PC>`: This PC's name (by default, the machine's).

## hedy team now

Sync the team now (or see whether you were let in)

```sh
hedy team now [OPTIONS]
```

## hedy team link

The current project's memory becomes the team's

```sh
hedy team link [OPTIONS]
```

## hedy team notes

The team's notes

```sh
hedy team notes [OPTIONS]
```

## hedy team add

Add a team note to the current project

```sh
hedy team add [OPTIONS] <TEXT>...
```

**Arguments**

- `<TEXT>...`: The note's text.

**Options**

- `--everyone`: To the team layer (always in context; a member's is a suggestion).
- `--category <CATEGORY>`: decision, convention, rule or preference. Default: `convention`.

## hedy team publish

Move a note of this PC (`hedy memory` lists them) to the team

```sh
hedy team publish [OPTIONS] <ID>
```

**Arguments**

- `<ID>`: The note's id.

**Options**

- `--everyone`: To the team layer.

## hedy team review

The suggestions, or accept or turn one down

```sh
hedy team review [OPTIONS] [ID]
```

**Arguments**

- `[ID]`: The suggestion (the end of its id).

**Options**

- `--accept`: Accept it.
- `--reject`: Turn it down.
- `-y, --yes`: Accept without showing it or asking.

## hedy team role

Change a person's role (admins)

```sh
hedy team role [OPTIONS] <--admin|--member> <PERSON>
```

**Arguments**

- `<PERSON>`: Their name or the start of their id.

**Options**

- `--admin`: Admin.
- `--member`: Member.

## hedy team remove

Remove a person from the team (admins), or a PC

```sh
hedy team remove [OPTIONS] <WHO>
```

**Arguments**

- `<WHO>`: Their name or their id.

**Options**

- `--pc`: It is a PC, not a person.
- `-y, --yes`: Without asking.

## hedy team rename

Rename the team, or a person (admins)

```sh
hedy team rename [OPTIONS] <NAME>
```

**Arguments**

- `<NAME>`: The new name.

**Options**

- `--person <PERSON>`: The person (their name or id).

## hedy team leave

Leave the team on this PC

```sh
hedy team leave [OPTIONS]
```

**Options**

- `-y, --yes`: Without asking.
- `--here`: Only forget the team on this PC, without asking to leave (an admin removes it later).

