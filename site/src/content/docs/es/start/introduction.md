---
title: Introducción
description: Qué es Hedy, para quién es y qué hace y qué no.
---

Hedy es una app de escritorio y un comando `hedy` para trabajar con varias IAs de programación, y
varias cuentas de cada una, desde un solo lugar.

![La pantalla de inicio de Hedy: lo que te espera en cada proyecto y el uso del plan de cada cuenta](../../../../assets/es/home.png)

## Para quién es

Le sacarás más provecho a Hedy si:

- Tienes más de una suscripción (una cuenta de Claude del trabajo y otra personal, un plan de
  ChatGPT, uno de Kimi Code…) y quieres que cada proyecto use siempre la correcta.
- Usas más de una IA y quieres pasarle una tarea a otra cuando una llega a su límite.
- Quieres revisar cada cambio antes de que toque tu carpeta.

## Qué hace

- **Cuentas y proveedores.** Claude Code, Codex, Gemini CLI, Kimi Code y Antigravity con tus
  suscripciones, y DeepSeek, GLM, Kimi y Gemini por API key. Cada proyecto sabe qué cuenta usa.
- **Tareas en su propia copia.** Cada tarea trabaja en un git worktree aparte, así que puedes
  tener varias a la vez y tu carpeta no cambia hasta que aceptas.
- **Revisar y luego aceptar.** Ve el diff, comenta líneas, revisa el cambio contra tus reglas
  escritas y únelo con un mensaje de commit ya escrito.
- **Uso del plan y límites.** Los mismos números que da `/usage`, para cada cuenta. Cuando llegas a
  un límite, Hedy te ofrece esperar, pasar la tarea a otra IA o usar una API key.
- **Memoria y habilidades que tú apruebas.** Los agentes proponen notas y habilidades paso a paso;
  nada se usa hasta que lo apruebas.
- **Flujos.** Varias IAs en una tarea: una planea, otra implementa, los tests deciden si sigue, otra
  revisa y tú apruebas.
- **La terminal.** `hedy do "<pedido>"` corre una tarea y la sigue en vivo. Todo lo que haces en la
  app también lo puedes automatizar desde la línea de comandos.

## Qué no hace

- **No reemplaza las CLIs.** Hedy corre los binarios oficiales `claude`, `codex`, `gemini`, `kimi`
  y `agy`, sin modificar. Tú los instalas e inicias sesión con su propio login.
- **Nunca ve tus tokens de sesión.** Cada cuenta de suscripción vive en la carpeta de su CLI; Hedy
  solo elige qué carpeta usar al lanzarla.
- **Nunca cambia de cuenta solo.** Ante un límite, te pregunta.
- **No tiene servidor.** Todo corre en tu computadora, sin telemetría y sin cuenta con nosotros.

Por ahora, Hedy funciona en distribuciones de Linux basadas en Arch. Otras distros, macOS y Windows
están en desarrollo; mira [Instalación](/hedy/es/start/installation/).

## Siguientes pasos

- [Inicio rápido](/hedy/es/start/quick-start/): de cero a tu primera tarea aceptada.
- [Instalación](/hedy/es/start/installation/): paquetes, requisitos y actualizaciones.
- [Principios](/hedy/es/concepts/principles/): las reglas que Hedy cumple en el código.
