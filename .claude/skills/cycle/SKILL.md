---
name: cycle
description: Use when Mikey says /cycle start, "keep going" or "run the wiki" in the hub. Makes this session the wiki's conductor. It starts fresh cloud sessions that write Wanted articles and link the wiki, three at a time, checks each page itself, and keeps the run going until Mikey stops it.
argument-hint: "[start [topics]]"
---

# The wiki's conductor

**This session is the conductor.** It starts the other sessions, watches
them, checks their pages and reports to Mikey. It writes no article
itself. It works in a cloud session (create_session, send_message,
send_later) or in the desktop app. If it cannot start a session, it says
so and gives Mikey the prompt to paste.

The jobs, in order, are in `.claude/skills/cycle/order.md`. The prompt of
each job is in `.claude/skills/cycle/brief.md`.

## The rules (Mikey, 2026-12-06)

- **Three sessions at once.** All wiki jobs are light. A `_tools/` job
  counts as two, because it builds the site.
- **One link pass at a time,** and not beside a `_tools/` job. Only the
  link pass changes pages that other sessions wrote, and only it changes
  the Map page.
- **An article session changes only its own page** and its tick in
  `wiki/Background/Wanted articles.md`. Two article sessions never take
  the same line.
- **Page changes go to `main`** (the hub's `/finish`). A session that may
  not push to `main` opens a PR and merges it itself once
  `python3 _tools/check.py` passes. A change to `_tools/`, `.github/` or
  `.claude/` is a PR that Mikey reviews. Nobody else merges it.
- **Keep going until Mikey stops it.** The run has no fixed length.

## Steps

1. `git fetch origin` and read `order.md`. If Mikey named topics, take
   them first.
2. Pick the first three jobs that the rules allow. Show Mikey a short
   table: each job, its Wanted number, and "now". Say that each session
   uses usage. Do not wait for an answer.
3. Start each one with create_session: the hub repo
   (`https://github.com/nowmichaelclark/hub`) as source_url, the tag
   `hub-run`, a title "Hub run: <job>", and the brief from `brief.md`,
   filled in.
   - The start is safest on Mikey's own turn. If a start is refused on a
     later turn, tell Mikey in one line to say "keep going", and start
     it on his turn.
   - If a start fails with "Workspace requires trust approval", tell
     Mikey at once. Only he can answer it.
4. Make sure that you wake again: send_later in 20 minutes, with the
   message "Conductor: check the hub run". Keep one wake-up scheduled
   while any session runs.
5. On each wake, look at each session (get_session, then list_events with
   kinds `assistant` and `result`).
   - **Done:** check the result yourself. A summary is not proof. The page
     is on `origin/main`, `python3 _tools/check.py` passes, its Wanted line
     is ticked, and the References hold real sources (open two of them).
     Read the lead and one section for the plain style and for facts that
     no source supports. If it is good, tell Mikey in one line and start
     the next job. If not, send the session what to fix.
   - **Quiet:** no new event for about 20 minutes and no result. It
     probably waits on a permission prompt. Tell Mikey at once, with the
     session's title. Do not wait longer.
   - **Failed:** read why. Start it again once if the cause is named and
     fixed. Otherwise tell Mikey.
6. After every three articles that land, the next job is a link pass, if
   none runs.
7. When Mikey says stop, or no job is left, start nothing new. When the
   last session ends, give the summary: each session, its page or PR,
   what is left in `order.md`, and **Weak spots**. Offer to archive the
   finished sessions (archive_session).

Write to Mikey in the plain style (`/plain-style`).
