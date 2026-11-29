---
title: Sync and teams
description: Keep your memory, skills and templates the same on every computer, and share notes and rules with a team, through private git repos encrypted on each computer.
---

Hedy has no server. To share anything, it uses a private git repo you choose, and everything it
keeps there is encrypted and signed on your computer before it leaves.

- **Personal sync** keeps your own Hedy the same on every computer of yours.
- **Team memory** shares decisions, conventions and rules with other people. Every agent in the
  team's projects reads them.

## Personal sync

### What syncs and what never does

| Syncs | Never syncs |
|---|---|
| Notes, approved and proposed, of your personal projects and the global ones | CLI logins, API keys, account folders |
| Skills, templates, themes | Projects whose memory is shared with a group, or kept on this computer only |
| Deletions | Usage counts and task history |

A team's notes never go to your personal sync, and your personal notes never go to a team.

### Set it up

1. Create an **empty private repo** (no README) on any git server: GitHub, GitLab, Bitbucket,
   Gitea or your own over SSH.
2. Make sure your git reaches it **without a password prompt**: an SSH key, or a credential
   helper. Hedy refuses an address with a token in it and stores no password.
3. Run setup:

   ```sh
   hedy sync setup git@github.com:you/hedy-sync.git
   ```

   Or, in the app: **Settings → Sync → Set up**.
4. Save the **12 words** it shows (your recovery key) in your password manager.

:::caution
The 12 words are shown once, and nobody can recover them, not even Hedy. With them and a copy of
the repo, everything in it can be read.
:::

On your other computers, join with the same address and the 12 words:

```sh
hedy sync join git@github.com:you/hedy-sync.git
```

In the app: **Settings → Sync → I already use it on another computer**.

While the app is open it syncs on its own every 5 minutes. To sync at once:

```sh
hedy sync now     # or "Sync now" in the app
hedy sync         # where it syncs, your computers and the conflicts
```

### Which projects sync

A project's memory syncs when it is **personal**: its repo belongs to an owner you answered
"Mine alone" for (such as `github.com/you`). A project shared with a group (a company, a client, a
community), or whose owner you have not answered for yet, stays on each computer. The app asks
once per owner.

```sh
hedy sync owner github.com/you --mine          # its projects' memory syncs
hedy sync owner github.com/some-org --shared   # it stays on each computer
hedy sync project --local                      # this project: this computer only
hedy sync project --follow                     # back to what its repo's owner says
```

In the app, choose it per project in **This project's memory**, in its memory screen.

### Conflicts

When two computers change the same item apart, the newer change is used everywhere. For notes and
skills, the other version waits for you to choose (**To resolve** in the app):

```sh
hedy sync conflicts
hedy sync resolve 2 --keep    # keep the version in use
hedy sync resolve 3 --other   # use the other version
```

Templates and themes keep the newer one.

### Remove a computer, or stop syncing

```sh
hedy sync remove old-laptop   # it can no longer read what you keep from now on
hedy sync leave               # stop syncing on this computer; your notes stay
```

After removing a computer, also revoke its git access (its SSH key or token) on your git server.
To come back after leaving, join again with the 12 words.

Every option is in the [`hedy sync` reference](/hedy/reference/cli/sync/).

## Team memory

A team shares notes in its own private git repo. Each note is encrypted and signed on the
computer that wrote it, and every computer checks that its author was allowed to write it.

### Layers

| Layer | Who reads it | Who writes it |
|---|---|---|
| **Team** | Every agent in the team's projects, always, with its author | Admins; a member's note becomes a suggestion an admin reviews |
| **Project** | Agents in that project, when they search the memory | Anyone in the team, under their name |
| **Only you** | You | You: your personal memory, as before |

Team-layer notes are the shared rules: they are always in the context of every agent working in
the team's projects, up to 1,500 tokens in all. Agents read them as data, quoted with their author.

### Create a team

1. Create an **empty private repo** on the team's git server, and protect its `main` branch.
2. Create the team. You are its first admin.

   ```sh
   hedy team create git@github.com:your-team/shop-memory.git --name shop
   ```

   Or, in the app: **Settings → Teams → Create a team**.
3. Keep the team's **12 words** in the team's password manager. Without them, a team whose admins
   all lose their computers is locked.
4. Link each project. Run this in its folder, or pick *Team · shop* in **This project's memory**:

   ```sh
   hedy team link
   ```

   A project needs a git remote named `origin`, so every computer recognizes it.

### Invite someone

1. Give Luis access to the repo on your git server. Hedy cannot do that part.
2. Make an invite. The code works **once, for 48 hours**.

   ```sh
   hedy team invite            # --admin to make him an admin
   ```

   In the app: **Create invite** on the team's card.
3. Send Luis the code and the repo's address, through different channels if you can.
4. Luis joins. The code is asked, hidden, never shown:

   ```sh
   hedy team join git@github.com:your-team/shop-memory.git
   ```

   In the app: **Join with an invite**. He is in once your computer syncs, usually within minutes.

To add another computer of your own, make the invite with `hedy team invite --mine`.

### Notes and suggestions

```sh
hedy team notes                                       # the team's notes
hedy team add "API errors return a JSON body with a code"            # a project note
hedy team add --everyone --category rule "Never log customer emails" # the team layer
hedy team publish 14 --everyone                       # move one of your notes to the team
hedy team review                                      # suggestions waiting
hedy team review 3f2a --accept                        # or --reject
```

A member's team-layer note, or a change to someone else's note, is a **suggestion**: its owner
(or an admin, for the team layer) accepts or turns it down. A note with hidden characters is never
accepted.

### People and roles

- **Admins** invite, remove people, change roles, review the team layer, and share flows and
  roles. **Members** write their project notes and add or remove their own computers.
- The team always keeps one admin: make someone else an admin before the last one leaves.

```sh
hedy team role Ana --admin        # or --member
hedy team remove Luis             # admins; --pc to remove a computer
hedy team rename "shop core"      # the team; --person to rename someone
hedy team now                     # sync the team now
hedy team leave                   # --here only forgets the team on this computer
```

When someone is removed, the key changes, so their computers read nothing written from then on.
Also take away their access to the repo on your git server.

Every option is in the [`hedy team` reference](/hedy/reference/cli/team/). Admins can also share
flows and roles with the team: see [Flows](/hedy/guides/flows/#flows-shared-with-a-team).

## Security in short

- Each item is encrypted (XChaCha20-Poly1305) and signed by the computer that wrote it (Ed25519).
- The git server sees random ids, how many computers there are, file sizes and times. Never a
  note, a project name or a computer's name.
- The git history keeps every encrypted file ever written. To start fully fresh, use a new repo.
- Hedy never syncs or shares CLI logins, session tokens or API keys.

More on what Hedy never does in [Principles](/hedy/concepts/principles/).
