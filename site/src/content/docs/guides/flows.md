---
title: Flows with several AIs
description: Run one task through a team of AI roles, with tests as a gate, a reviewer and your approval, from the app or the terminal.
---

A flow is a team of AIs working on one task, step by step. A programmer writes the code, the
tests decide whether it holds, a reviewer gives a verdict, and you approve. Each step can use its
own account and model.

![Flows: architect, programmer, tests, reviewer and your approval on a canvas](../../../assets/flows.png)

By default a task uses one AI, which is usually the cheapest way to get it done. Pick a flow when
you want what it adds: tests that must pass, a second look, or your OK halfway through.

## Run a flow

From the terminal, inside a project:

```sh
hedy flow run essential "Add a discount code field to the checkout"
```

Hedy follows the flow there: each role's start, each check, the end. It asks you the approvals,
the plan and the permissions as they come. When it ends, the changes wait for your review like
any task.

In the app, open a project's **Flows** tab, pick a flow and choose **Run**. Or, when you write a
new task, pick a flow under **Change code** ("Or with a flow of several AIs") instead of one AI.

## What a flow is made of

| Step | What it does |
|---|---|
| **Role** | One AI with its instructions, such as Programmer or Reviewer |
| **Condition** | A check that decides where to go: the tests pass, the changes follow your rules, or the review approves |
| **At once** | Several read-only roles on the same work, such as a reviewer and a security check |
| **Your approval** | The flow waits for you: **Approve** goes on, asking for changes sends it back with what you wrote |
| **Start** and **End** | Where it begins, and where the changes are left for your review |

### Ways back and the round cap

A condition that fails sends the work back to an earlier role, with what went wrong: the last
lines of the failing tests, or the review. Each way back has a **maximum of rounds**, from 1 to 10.
On the canvas it reads, for example, "fail · max 2".

When the rounds run out, the flow stops and leaves the changes for your review. Accept them,
discard them, or choose **One more round**.

### Tests run isolated

A tests condition runs the project's test command (or the one the flow names) in the task's
copy, isolated: no network, the system read-only, only the copy writable. On Linux this uses
bubblewrap; if it is missing, the flow stops and tells you to install it.

## Hedy's templates

| Template | Key | What it does |
|---|---|---|
| **Essential** | `essential` | Recommended, light. A programmer writes the request's tests first, then the code; the tests are the gate (back up to 2 rounds). |
| **Focused review** | `focused-review` | Medium. As Essential, plus a reviewer that sends the work back only for a concrete error. |

```sh
hedy flow list            # Hedy's templates, the project's flows and the global ones
hedy flow show essential  # a flow as text
```

A flow as text looks like this:

```yaml
name: Focused review
steps:
  - role: test-first
  - check: tests
    on_fail: 1
    max_rounds: 2
  - role: focused-reviewer
  - check: verdict
    on_fail: 1
    max_rounds: 1
triggers: [manual]
```

## Make your own

Templates are read-only. Copy one and change the copy.

```sh
hedy flow new careful --from focused-review   # a project flow; --global for every project
hedy flow edit careful                         # opens it in $EDITOR, checked on save
hedy flow import ./careful.txt                 # a flow written as text; --replace to overwrite
```

`hedy flow edit` saves only a flow that can run. If something does not hold, it says which line
and offers to reopen your changes. An imported or copied flow starts by hand only.

In the app, the **Flows** tab shows the same flow as a **Canvas** or a **List**:

- **Duplicate to edit** makes your copy of a template.
- **Add step**, or the **+** on a line, inserts a step after the selected one. Drag a step's dot
  onto another step to connect them.
- The side panel sets the step's role, model, account, where it goes next and how many rounds a
  way back may take.
- Problems are listed as you edit. **Save** and **Run** stay off until none are left.

### A project's default

```sh
hedy flow default essential   # the project's "Change code" tasks start with this flow
hedy flow default             # shows the current default
hedy flow default --clear     # back to one AI
```

In the app: **Use by default** on any flow that can run.

### After a task ends

Turn on **When a task of the project ends** in a flow's panel. When a normal task of the project
ends with changes, that flow takes it on in the same copy: its reviewers see the changes and its
programmer can fix them. It only applies to the project's own flows. The composer tells you
before you send a task that a flow will take it on.

## The role library

Roles are the AIs a flow uses. Hedy ships these:

| Role | Id | Can |
|---|---|---|
| Architect | `architect` | Read only; writes the plan |
| Programmer | `programmer` | Write and run commands |
| Programmer with tests | `test-first` | Write the request's tests, then the code |
| Tester | `tester` | Write and run the tests |
| Reviewer | `reviewer` | Read only; gives a verdict |
| Focused reviewer | `focused-reviewer` | Read only; sends work back only for a concrete error |
| Security | `security` | Read only; looks for security and privacy problems |

```sh
hedy roles                                  # list
hedy roles show reviewer                    # a role as text
hedy roles new api-reviewer --from reviewer # copy one and open it in your editor
hedy roles edit reviewer                    # your version replaces Hedy's in this project
hedy roles remove reviewer                  # Hedy's comes back
```

See the [`hedy flow`](/hedy/reference/cli/flow/) and [`hedy roles`](/hedy/reference/cli/roles/)
references for every flag, including `--model`, `--permissions`, `--yes` and `--json` for
scripts.

## Flows shared with a team

In a project linked to a [team](/hedy/guides/sync-and-teams/), admins can share flows and roles.
They show under "The team's" and are read-only; duplicate one to change it.

```sh
hedy flow share careful           # admins only; reaches the others on the next sync
hedy flow unshare careful
hedy roles share api-reviewer
hedy roles unshare api-reviewer
```

A shared flow never carries an account: each person runs it with their own. A shared role cannot
replace one of Hedy's roles.

A team flow that runs its own test command does not start until you allow that exact command on
your computer. The app asks in the run dialog ("I allow these commands on this PC"), and
`hedy flow run` asks in the terminal. To allow it ahead of time:

```sh
hedy flow allow "npm test"
```

If the command changes, Hedy asks again.
