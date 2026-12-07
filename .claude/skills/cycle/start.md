# Start mode: keep three sessions running

Mikey starts it with `/cycle start`, or `/cycle start <jobs>`. He can
also say "continue the queue", "keep going" or "run the wiki". This
copies the conductor of Ballad Falls and Broken Friends (H1).

**This session is the conductor.** It starts the other sessions as fresh
sessions, sends each one "go" when its turn comes, watches them, checks
their pages and reports. It does no job itself. In a cloud session it
uses create_session, send_message, list_sessions, get_session,
list_events and send_later. In the desktop app it uses the app's own
session tools. If it cannot start a session, it says so and gives Mikey
the briefs to paste.

**Start sessions only on Mikey's own turn.** A start can be refused on a
turn that a timer or a session's note began. A message to a running
session still works. So start every session of the run on Mikey's turn.
The later ones wait for your "go".

## The rules

- **Three sessions at once.** All wiki jobs are light. A tools job counts
  as two, because it builds the site.
- **One link pass at a time,** and not beside a tools job.
- **No shared files.** Two article sessions never take the same line.
- **Keep going until Mikey stops it.** A run has no limit on the number
  of sessions. When a session ends, send "go" to the next safe one.

## Steps

1. Run `git fetch origin`. Read `plan/QUEUE.md`. If Mikey named jobs,
   they go first.
2. Pick the run: the jobs in the order of the tables, with a link pass
   after every three articles. Show Mikey a short table: each job and
   "now" or "waits". Say that each session uses usage. Do not wait for
   an answer, because Mikey asked for the start.
3. Start every session of the run now with create_session: the source
   `https://github.com/nowmichaelclark/hub`, the tag `hub-run`, the title
   "Hub run: <job>", and the brief from `brief.md`. The first three
   start now. The others get the WAIT FIRST line.
   **If a start fails with "Workspace requires trust approval"**, tell
   Mikey at once. Only he can answer it. Start the other sessions.
4. Keep a ledger in your scratchpad: each job, its session id and its
   state. Then you keep the run after the conversation is summarized.
   Write `plan/QUEUE.md` again at the end of the run, and push it to
   `main`.
5. Make sure that you wake again. A session's note (send_message to
   "@parent") wakes you when it ends. Keep one send_later wake-up 20
   minutes ahead as well, for a session that stops without a note. Its
   text can be stale when it fires: the ledger is the truth. A wake-up
   can also fire hours late after a restart of this session's worker
   (13:56 fired at 19:41 on 2026-12-06). Then read every session's state
   before you act.
6. On each wake, look at each running session (get_session, then
   list_events with kinds `assistant` and `result`).
   - **Done:** check the result yourself. A summary is not proof. Run
     `python3 .claude/skills/cycle/check_page.py "Background/<title>"`:
     the page is on `origin/main`, the Wanted line is ticked, See also
     repeats no body link, and each reference answers. A 403 from a bot
     check or a timeout from the cloud is not proof of a bad source: name
     it in the report. Read the lead and one section for facts that no
     source supports. For a tools PR, build the site
     (`python3 _tools/build.py --out <scratchpad>/site`, in a venv with
     `pip install otterwiki==2.26.2`) and look at the page yourself. If it is
     good, send "go" to the next waiting session that the rules allow,
     and tell Mikey in one line. If not, send the session what to fix.
   - **Quiet:** no new event for about 20 minutes and no result. It
     probably waits on a permission prompt. Tell Mikey at once, with the
     session's title. Do not wait longer.
   - **Failed:** read why. Send it "go" again once if the cause is named.
     Otherwise tell Mikey.
   - **Usage limit:** a session that stops with "You've hit your ... limit"
     keeps its commits on its branch. When the limit resets, tell it to
     go on from its branch. Tell Mikey once, and offer two at a time
     instead of three.
7. When no session waits and the queue has more work, you may not be able
   to start one from this turn. Try once. If it is refused, tell Mikey in
   one line to say "keep going", and start the next run on his turn.
8. When Mikey says stop, send no new "go". When the last session ends,
   give the summary: each session, its page or PR, what is left, and
   **Weak spots**. Write `plan/QUEUE.md` again. Offer to archive the
   finished sessions (archive_session).
