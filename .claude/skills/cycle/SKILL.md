---
name: cycle
description: Use at the start of a hub session, or when Mikey asks what is next for the wiki. Reads plan/QUEUE.md and names the next job. With start, or when Mikey says "continue the queue", "keep going" or "run the wiki", makes this session the conductor, which starts a slew of fresh sessions at once and keeps three running until Mikey stops it.
argument-hint: "[start [jobs]]"
---

# The cycle of the wiki

This copies Ballad Falls and Broken Friends (H1 in `plan/decisions.md`).
A session is one Claude Code session on the hub. It runs in the Claude
app or in a cloud session on Mikey's phone. One session runs at a time,
or three when `/cycle start` starts them.

## Pick the next job

1. Run `git fetch origin`. If this branch is behind `origin/main`, run
   `git pull --rebase origin main`. Read `plan/QUEUE.md`.
2. Tell Mikey in a few lines what is done and which job is next.
3. If he names a job, do that job with its skill (the table below).

## Start mode

If Mikey types `/cycle start` (or `/cycle start <jobs>`), or says
"continue the queue", "keep going" or "run the wiki", follow
`.claude/skills/cycle/start.md`. This session becomes the conductor.

## The jobs

| Job | What it does | Skill | Model, effort |
|---|---|---|---|
| Article | Writes one line of Wanted articles | `/write-article` | Opus 5.5, high |
| Link pass | Links the new pages back, and keeps the Map page | `brief.md` | Opus 5.5, medium |
| Tools | Changes `_tools/` in a PR that Mikey reviews | `brief.md` | Opus 5.5, high |
| Verify | Checks a page's facts against its sources | `/verify` | Opus 5.5, high |

An article session changes only its own page and its tick in Wanted
articles. Only a link pass changes pages that other sessions wrote, and
only it changes the Map page. The briefs are in
`.claude/skills/cycle/brief.md`.

## Rules of every session

- The hub's `CLAUDE.md` holds. Never invent a source.
- **Links** (H2): the first mention of each subject that has a page, and
  See also. The standard is in `.claude/skills/write-article/standard.md`.
- **Page changes go to `main`** (the hub's `/finish`). A session that may
  not push to `main` opens a PR and merges it itself once
  `python3 _tools/check.py` passes. `plan/` files go to `main` the same
  way. A change to `_tools/`, `.github/` or `.claude/` is a PR that
  Mikey reviews.
- **One job per session.** Ideas for later go in `plan/inbox.md`, one
  line each.
- **Report facts that you checked**, and end with **Weak spots**: the
  real problems that you found, or "none".

Write to Mikey in the plain style (`/plain-style`).
