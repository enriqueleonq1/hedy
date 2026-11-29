---
title: "hedy template"
description: "Prompt templates for Hedy's chat, global or for the project"
sidebar:
  order: 15
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Prompt templates for Hedy's chat, global or for the project

```sh
hedy template [OPTIONS] [COMMAND]
```

**Subcommands**

- [`list`](#hedy-template-list): List the current project's templates and the global ones (default)
- [`add`](#hedy-template-add): Save a template; write `{name}` wherever you want to fill something in when using it
- [`remove`](#hedy-template-remove): Delete a template (the examples can be restored from Settings)

## hedy template list

List the current project's templates and the global ones (default)

```sh
hedy template list [OPTIONS]
```

## hedy template add

Save a template; write `{name}` wherever you want to fill something in when using it

```sh
hedy template add [OPTIONS] --text <TEXT> <NAME>
```

**Arguments**

- `<NAME>`: Template name.

**Options**

- `--project`: Only for the current project (by default, for all of them).
- `--text <TEXT>`: The request text, e.g. "Write tests for {file}".

## hedy template remove

Delete a template (the examples can be restored from Settings)

```sh
hedy template remove [OPTIONS] <NAME>
```

**Arguments**

- `<NAME>`: Template name.

**Options**

- `--project`: Delete the current project's one (by default, the global one).

