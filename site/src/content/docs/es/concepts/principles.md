---
title: Principios
description: Las reglas que Hedy sigue con tus cuentas, tu código y tus datos, cumplidas en el código.
---

Hedy trabaja con tus suscripciones, tus API keys y tu código. Estas reglas se cumplen en el
código, no son solo una promesa escrita aquí.

## 1. Hedy nunca toca tus tokens de sesión

Cada cuenta de suscripción vive en la carpeta de su CLI: `CLAUDE_CONFIG_DIR` para Claude Code,
`CODEX_HOME` para Codex, `GEMINI_CLI_HOME` para Gemini CLI y `KIMI_CODE_HOME` para Kimi Code.
Inicias sesión con el login oficial de la CLI, y la sesión se queda en esa carpeta.

Hedy nunca lee, copia ni guarda lo que hay dentro. Solo elige qué carpeta usa la CLI al lanzarla.
Para saber si una cuenta tiene sesión, se lo pregunta a la propia CLI.

Antigravity no permite elegir carpeta, así que Hedy admite una sola cuenta de Antigravity por
computadora.

## 2. Binarios oficiales, sin modificar

Hedy corre los `claude`, `codex`, `gemini`, `kimi` y `agy` que tú instalaste, con sus interfaces
oficiales y documentadas. No los parchea, no los reemplaza ni usa versiones modificadas. Cuando
quieres la CLI tal cual, `hedy run` la abre con la cuenta del proyecto.

Antes de lanzar una CLI, Hedy quita las variables de entorno que cambiarían en silencio la cuenta o
la facturación, como `ANTHROPIC_API_KEY`, `CLAUDE_CODE_OAUTH_TOKEN`, `OPENAI_API_KEY` o
`GEMINI_API_KEY`. Así, una API key olvidada en tu shell no puede quedarse con una sesión de
suscripción.

## 3. Nunca cambia de cuenta al llegar a un límite

Cuando una cuenta llega al límite de su plan, Hedy te avisa y te ofrece tres opciones:

- Esperar a que el límite se renueve.
- Pasar la tarea a otro proveedor.
- Usar una API key de pago.

Nunca mueve tu trabajo a otra cuenta de suscripción por su lado. Tú decides.

## 4. Los proyectos protegidos son opcionales

Por defecto, cualquier cuenta puede trabajar en cualquier proyecto. Cuando proteges un proyecto,
solo usa su cuenta asignada, y esa cuenta no se ofrece en ningún otro lado:

```sh
hedy use trabajo --protect
```

Nada queda protegido ni bloqueado hasta que tú lo pides.

## 5. Las API keys van al llavero del sistema

Las keys de DeepSeek, GLM, Kimi y Gemini se guardan en el llavero del sistema operativo, nunca en
un archivo. `hedy doctor` solo revisa que la key esté ahí; nunca la muestra.

## 6. Tú apruebas lo que la IA recuerda

Los agentes pueden proponer notas de memoria («los precios se guardan en USD») y habilidades paso
a paso, pero una propuesta no hace nada hasta que la apruebas. Los agentes solo leen notas
aprobadas.

```sh
hedy memory          # notas aprobadas y propuestas pendientes
hedy memory approve 12
```

Las notas que escribes tú con `hedy memory add` quedan aprobadas al momento. Una sesión de IA no
puede aprobar nada.

## 7. Tu repositorio queda limpio

Los archivos que Hedy escribe dentro de un repositorio, como las copias de las tareas en
`.hedy/`, se agregan a `.git/info/exclude`. Nunca aparecen en `git status` ni terminan en un
commit.

## 8. Todo es local

No hay servidor de Hedy, ni telemetría, ni cuenta con nosotros. Tus datos se quedan en tu
computadora. La sincronización personal y la memoria de equipo pasan por un repositorio git
privado tuyo (o de tu equipo), y todo lo que hay en él va cifrado desde cada computadora.

## Ver también

- [Cómo funciona Hedy](/hedy/es/concepts/how-it-works/)
- [Cuentas](/hedy/es/guides/accounts/)
- [Memoria y habilidades](/hedy/es/guides/memory/)
