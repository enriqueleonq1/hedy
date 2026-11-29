---
title: "hedy account"
description: "Manage accounts"
sidebar:
  order: 19
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Manage accounts

```sh
hedy account [OPTIONS] <COMMAND>
```

**Subcommands**

- [`add`](#hedy-account-add): Register an account and open the official login
- [`list`](#hedy-account-list): List the accounts
- [`login`](#hedy-account-login): Open the official login of a subscription account, or ask for the API key
- [`remove`](#hedy-account-remove): Stop using an account in Hedy (its folder is not deleted)
- [`rename`](#hedy-account-rename): Change an account's display name (its id and folder stay the same)
- [`default`](#hedy-account-default): Set the account for projects that have none assigned
- [`url`](#hedy-account-url): Set the address an API-key account calls (e.g. the GLM Coding Plan or Kimi Code)
- [`vpn`](#hedy-account-vpn): Make an account work only with an active VPN (on/off); without a state, shows it

## hedy account add

Register an account and open the official login

```sh
hedy account add [OPTIONS] <--claude|--codex|--gemini|--kimi|--antigravity|--api <PROVIDER>> <NAME>
```

**Arguments**

- `<NAME>`: Display name, for example "Personal Claude".

**Options**

- `--claude`: Claude Code subscription.
- `--codex`: ChatGPT subscription with Codex.
- `--gemini`: Gemini CLI (Code Assist Standard/Enterprise).
- `--kimi`: Kimi Code subscription.
- `--antigravity`: Antigravity CLI with your personal Google account (one per computer).
- `--api <PROVIDER>`: API-key provider: kimi, gemini, deepseek or glm.
- `--api-url <URL>`: This account's own address (e.g. the GLM Coding Plan).
- `--default-folder`: Use the folder the CLI already uses by default (e.g. ~/.claude) instead of creating one.
- `--color <COLOR>`: Color: blue, purple, green, orange, cyan, pink, yellow, teal or #RRGGBB.
- `--no-login`: Do not open the login at the end.

## hedy account list

List the accounts

```sh
hedy account list [OPTIONS]
```

## hedy account login

Open the official login of a subscription account, or ask for the API key

```sh
hedy account login [OPTIONS] <ACCOUNT>
```

**Arguments**

- `<ACCOUNT>`: Account id (see `hedy account list`).

## hedy account remove

Stop using an account in Hedy (its folder is not deleted)

```sh
hedy account remove [OPTIONS] <ACCOUNT>
```

**Arguments**

- `<ACCOUNT>`: Account id (see `hedy account list`).

**Options**

- `--reassign <ACCOUNT>`: First move the projects that use the removed account to this one.

## hedy account rename

Change an account's display name (its id and folder stay the same)

```sh
hedy account rename [OPTIONS] <ACCOUNT> <NAME>
```

**Arguments**

- `<ACCOUNT>`: Account id (see `hedy account list`).
- `<NAME>`: New name, e.g. "Claude home".

## hedy account default

Set the account for projects that have none assigned

```sh
hedy account default [OPTIONS] [ACCOUNT]
```

**Arguments**

- `[ACCOUNT]`: Account id (see `hedy account list`).

**Options**

- `--clear`: Remove the default account.

## hedy account url

Set the address an API-key account calls (e.g. the GLM Coding Plan or Kimi Code)

```sh
hedy account url [OPTIONS] <ACCOUNT> [URL]
```

**Arguments**

- `<ACCOUNT>`: Id of an API-key account.
- `[URL]`: e.g. https://api.z.ai/api/coding/paas/v4.

**Options**

- `--clear`: Go back to the provider's address.

## hedy account vpn

Make an account work only with an active VPN (on/off); without a state, shows it

```sh
hedy account vpn [OPTIONS] <ACCOUNT> [STATE]
```

**Arguments**

- `<ACCOUNT>`: Account id (see `hedy account list`).
- `[STATE]`: on or off. Possible values: `on`, `off`.

