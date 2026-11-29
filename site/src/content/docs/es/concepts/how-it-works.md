---
title: Cómo funciona Hedy
description: Tareas en git worktrees, la carpeta de la cuenta elegida al lanzar, cómo se maneja cada IA y dónde viven tus datos.
---

Hedy está entre tú y las CLIs oficiales de IA. No hace el trabajo de la IA: lanza la CLI correcta
con la cuenta correcta, en una copia segura de tu proyecto, y te da un solo lugar para seguir,
revisar y aceptar lo que hizo.

```text
   App de Hedy       comando hedy
        \               /
         \             /
       Hedy (mismos datos: ~/.local/share/hedy)
                  |
                  |  elige la carpeta de la cuenta, quita variables de facturación
                  v
   claude · codex · gemini · kimi · agy      o      agente por API key
                  |                                 (DeepSeek, GLM, Kimi, Gemini)
                  v
     la copia de la tarea: <proyecto>/.hedy/worktrees/<tarea>
                  |
                  |  revisas y aceptas
                  v
         commit + merge en tu rama
```

## Proyectos y cuentas

Un proyecto es un repositorio git que Hedy conoce. Cada proyecto tiene una cuenta; si no tiene,
usa tu cuenta por defecto. La eliges con `hedy use <cuenta>` en la carpeta, o desde los ajustes del
proyecto en la app.

Cuando Hedy lanza una CLI de suscripción, le indica la carpeta de esa cuenta (`CLAUDE_CONFIG_DIR`,
`CODEX_HOME`, `GEMINI_CLI_HOME` o `KIMI_CODE_HOME`) y nada más sobre la sesión. Las cuentas que
agregas con Hedy tienen su propia carpeta; `--default-folder` reutiliza la que la CLI ya usa, como
`~/.claude`. Hedy también quita variables como `ANTHROPIC_API_KEY` u `OPENAI_API_KEY`, para que la
CLI use siempre la sesión de la carpeta.

## Las tareas corren en git worktrees

Cada tarea que cambia código tiene su propio [git worktree](https://git-scm.com/docs/git-worktree):
una copia aparte en `.hedy/worktrees/`, en su propia rama `hedy/…`, creada desde tu commit actual.
Eso significa que:

- **Tu carpeta no cambia** mientras la IA trabaja. Puedes seguir editando o correr varias tareas a
  la vez.
- **Los builds y los tests siguen funcionando.** Las carpetas de dependencias ignoradas, como
  `node_modules` o `.venv`, se enlazan desde tu carpeta principal, así que no hay que reinstalar
  nada.
- **Aceptar es git normal.** Hedy hace el commit en la copia de la tarea y el merge en tu rama base,
  con tu git, tus hooks y tus credenciales. Si tu carpeta está en otra rama o tiene cambios sin
  commit, el commit se queda en la rama de la tarea y Hedy te dice por qué.
- **Descartar** borra la copia y su rama.

Las preguntas rápidas que no cambian código corren sin rama.

## Cómo se maneja cada IA

Hedy habla con cada CLI por su interfaz oficial y documentada:

| IA | Cómo la corre Hedy |
| --- | --- |
| Claude Code | `claude -p` con JSON en streaming |
| Codex | `codex app-server` |
| Gemini CLI, Kimi Code, Antigravity | ACP (Agent Client Protocol) |
| DeepSeek, GLM, Kimi, Gemini por API key | El agente propio de Hedy |

Sea cual sea la IA, sus pedidos para editar archivos o correr comandos se convierten en las mismas
tarjetas de permiso en la app y las mismas preguntas en la terminal. El modo de permisos de cada
proyecto (Manual, Aceptar ediciones o Automático) decide qué corre sin preguntar; los comandos
riesgosos y todo lo que está fuera de la copia de la tarea siguen preguntando. Los archivos que le
pediste a Hedy ocultar a la IA no se leen.

### Agentes por API key

Las keys de DeepSeek, GLM, Kimi y Gemini no necesitan una CLI. Hedy corre un agente pequeño propio
que le da al modelo unas pocas herramientas (listar, leer, buscar, escribir, editar y correr) y las
ejecuta él mismo. Las lecturas se quedan dentro de la copia de la tarea, y las escrituras y los
comandos pasan por las mismas tarjetas de permiso que con las CLIs.

### Comprobaciones después de cada turno

Si la forma de trabajar del proyecto las incluye, Hedy corre los tests del proyecto en la copia de
la tarea después del turno de la IA, aislados con bubblewrap y sin red. Un fallo vuelve a la IA
una vez; después, la tarea queda lista para ti con lo que falló.

## Memoria

Hedy le da a cada tarea tus notas y habilidades aprobadas, y deja que el agente proponga nuevas.
Con las CLIs esto pasa por un pequeño servidor de memoria local (un servidor MCP) que Hedy arranca
con la tarea; los agentes por API key reciben las mismas herramientas directamente. Las propuestas
esperan tu aprobación antes de que un agente las lea.

## Dónde viven tus datos

| Qué | Dónde |
| --- | --- |
| Proyectos, tareas, memoria, ajustes | `~/.local/share/hedy/hedy.db` |
| Carpetas de las cuentas que creó Hedy | `~/.local/share/hedy/accounts/<cuenta>` |
| API keys | el llavero del sistema |
| Copias de las tareas | `<proyecto>/.hedy/worktrees/`, excluidas de git |

Define `HEDY_DATA_DIR` para usar otra carpeta de datos. Sirve para probar Hedy sin tocar tu
configuración real:

```sh
HEDY_DATA_DIR=/tmp/hedy-test hedy status
```

## La app y el comando comparten todo

La app de escritorio y el comando `hedy` leen y escriben los mismos datos. Una tarea que empiezas
con `hedy do` aparece en la app, un plan puede esperar tu aprobación en la app, y una cuenta que
agregas en uno está en el otro. Usa el que te quede mejor en cada momento.

## Ver también

- [Principios](/hedy/es/concepts/principles/)
- [Tareas y revisión](/hedy/es/guides/tasks/)
- [La terminal](/hedy/es/guides/terminal/)
