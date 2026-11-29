---
title: "hedy account"
description: "Gestiona cuentas"
sidebar:
  order: 19
---

<!-- Generated from `hedy --help` by `HEDY_UPDATE_DOCS=1 cargo test -p hedy-cli docs_reference`. Do not edit. -->

Gestiona cuentas

```sh
hedy account [OPCIONES] <COMANDO>
```

**Subcomandos**

- [`add`](#hedy-account-add): Registra una cuenta y abre el login oficial
- [`list`](#hedy-account-list): Lista las cuentas
- [`login`](#hedy-account-login): Abre el login oficial de una cuenta de suscripción, o pide la API key
- [`remove`](#hedy-account-remove): Deja de usar una cuenta en Hedy (su carpeta no se borra)
- [`rename`](#hedy-account-rename): Cambia el nombre que ves de una cuenta (su id y su carpeta no cambian)
- [`default`](#hedy-account-default): Cuenta para los proyectos que no tienen una asignada
- [`url`](#hedy-account-url): Dirección que llama una cuenta por API key (p. ej. el GLM Coding Plan o Kimi Code)
- [`vpn`](#hedy-account-vpn): Que una cuenta trabaje solo con una VPN activa (on/off); sin estado, dice cómo está

## hedy account add

Registra una cuenta y abre el login oficial

```sh
hedy account add [OPCIONES] <--claude|--codex|--gemini|--kimi|--antigravity|--api <PROVEEDOR>> <NOMBRE>
```

**Argumentos**

- `<NOMBRE>`: Nombre visible, por ejemplo "Claude personal".

**Opciones**

- `--claude`: Suscripción de Claude Code.
- `--codex`: Suscripción de ChatGPT con Codex.
- `--gemini`: Gemini CLI (Code Assist Standard/Enterprise).
- `--kimi`: Suscripción de Kimi Code.
- `--antigravity`: Antigravity CLI con tu cuenta personal de Google (una por equipo).
- `--api <PROVEEDOR>`: Proveedor por API key: kimi, gemini, deepseek o glm.
- `--api-url <DIRECCIÓN>`: Dirección propia de esta cuenta (p. ej. el GLM Coding Plan).
- `--default-folder`: Usa la carpeta que la CLI ya usa por defecto (p. ej. ~/.claude) en vez de crear una.
- `--color <COLOR>`: Color: azul, morado, verde, naranja, cian, rosa, amarillo, turquesa o #RRGGBB.
- `--no-login`: No abre el login al terminar.

## hedy account list

Lista las cuentas

```sh
hedy account list [OPCIONES]
```

## hedy account login

Abre el login oficial de una cuenta de suscripción, o pide la API key

```sh
hedy account login [OPCIONES] <CUENTA>
```

**Argumentos**

- `<CUENTA>`: Identificador de la cuenta (mira `hedy account list`).

## hedy account remove

Deja de usar una cuenta en Hedy (su carpeta no se borra)

```sh
hedy account remove [OPCIONES] <CUENTA>
```

**Argumentos**

- `<CUENTA>`: Identificador de la cuenta (mira `hedy account list`).

**Opciones**

- `--reassign <CUENTA>`: Antes, pasa a esta cuenta los proyectos que usan la que quitas.

## hedy account rename

Cambia el nombre que ves de una cuenta (su id y su carpeta no cambian)

```sh
hedy account rename [OPCIONES] <CUENTA> <NOMBRE>
```

**Argumentos**

- `<CUENTA>`: Identificador de la cuenta (mira `hedy account list`).
- `<NOMBRE>`: Nombre nuevo, p. ej. "Claude casa".

## hedy account default

Cuenta para los proyectos que no tienen una asignada

```sh
hedy account default [OPCIONES] [CUENTA]
```

**Argumentos**

- `[CUENTA]`: Identificador de la cuenta (mira `hedy account list`).

**Opciones**

- `--clear`: Quita la cuenta por defecto.

## hedy account url

Dirección que llama una cuenta por API key (p. ej. el GLM Coding Plan o Kimi Code)

```sh
hedy account url [OPCIONES] <CUENTA> [DIRECCIÓN]
```

**Argumentos**

- `<CUENTA>`: Identificador de una cuenta por API key.
- `[DIRECCIÓN]`: p. ej. https://api.z.ai/api/coding/paas/v4.

**Opciones**

- `--clear`: Vuelve a la dirección del proveedor.

## hedy account vpn

Que una cuenta trabaje solo con una VPN activa (on/off); sin estado, dice cómo está

```sh
hedy account vpn [OPCIONES] <CUENTA> [ESTADO]
```

**Argumentos**

- `<CUENTA>`: Identificador de la cuenta (mira `hedy account list`).
- `[ESTADO]`: on u off [valores posibles: on, off].

