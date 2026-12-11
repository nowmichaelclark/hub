---
name: workflow
description: Use when Mikey starts a workflow session in ~/dev. Looks at how Broken Friends, Ballad Falls, Bent Fables and the wiki work together, checks their health, critiques the shared skills and rules, proposes changes for Mikey to pick, and makes the changes he picks in every repo.
argument-hint: "[a topic, or nothing for a full review]"
disable-model-invocation: true
model: claude-opus-5-5
effort: high
---

# Workflow: look after how the projects work

This session is about how the work runs, not about the game or the app.
It looks at the four repos together (`~/dev/brokenfriends`,
`~/dev/balladfalls`, `~/dev/bentfables`, `~/dev/hub`), the weekly radar, and Mikey's guide
(the wiki page `wiki/How Mikey works with the projects.md`). It finds what is
weak, says it in plain words, and changes what Mikey picks. Day-to-day work
happens in the repos' own sessions.

If Mikey gives a topic (`/workflow research`, `/workflow usage`), do only
that topic. With no topic, do the full review below. Keep the session to
one theme. Warn Mikey before anything long: he is on a usage-limited plan.

## 1. Get the facts

Check each fact yourself. Do not trust a summary.

1. Run `~/dev/tools/status.py` for the overview. In each repo, run
   `git fetch origin` and `git status -sb`. If a repo is
   on `main` and clean, run `git pull --ff-only`. If it is not, say so, and
   do not change it: another session may be at work there.
2. Run `~/dev/tools/drift.py`. It compares each repo with the shared
   standards in `hub/.claude/dev/shared/`.
3. Run the checks: `python3 tools/check-plan.py` and
   `python3 tools/check-docs.py` (Broken Friends and Bent Fables),
   `node tools/check-docs.mjs` (Ballad Falls), `python3 _tools/check.py`
   (the hub). Look at the last CI runs on `main`
   (`gh run list -L 5 --branch main`).
4. Run `python3 tools/workflow-cost.py` in the three projects. Note a
   number that climbs.
5. Read the Weak spots and the "Model check" lines of the last two weeks.
   They are in `git log --since=2.weeks` in Broken Friends and Bent Fables.
   In Ballad Falls and the hub, they are in the merged PRs
   (`gh pr list --state merged -L 30`). Look for a weak spot that comes
   back, or a step that sessions skip.
6. Read the inboxes (`plan/inbox.md`, and `docs/inbox.md` in Ballad
   Falls). Count the Radar, Scout and Lab lines, and how old they are.
7. Look at the radar routine: its last runs and what each one added. The
   schedule skill has the tool (`/schedule`, "list").
8. List the worktrees (`git worktree list` in each repo, and `~/dev/bf-wt/`)
   and the open PRs.

## 2. Compare and critique

- **Drift.** The same job has the same skill name and shape in each repo:
  `cycle` (with `start.md`), `build`, `fix`, `tune`, `hygiene`, `research`
  (with `scout.md` and `lab.md`), `birdseye`, `finish`, `plain-style`,
  `verify`. The allow lists in `.claude/settings.json` hold the base list.
  `drift.py` checks what it can. For the rest, diff the pairs (`diff` the
  two files). A difference must have a project reason, such as a play
  against a listen, and goes in `shared/allowed.md`. Any other difference
  is drift. Bent Fables (from December 2026) has `cycle` (two sessions at most),
  `build`, `tune` (for watched videos), `finish`, `verify` and
  `plain-style`. It
  copies another skill, with the same name, when it needs one. A skill
  that it does not have is not drift.
- **Truth.** Each rule in `CLAUDE.md`, `AGENTS.md` and the skills agrees
  with the decisions (`plan/decisions.md`, `docs/DECISIONS.md`) and with
  what the sessions really do.
- **Size and tokens.** Find which docs are near their limits, and what each
  session type reads before it starts work. Less to read is better.
- **Tools.** A check that you did by hand in more than one repo is a
  tool for `~/dev/tools` (its `README.md`). A tool that a project copies
  from the other stays in each repo, because CI sees one repo only.
- **Mikey's load.** Find what Mikey still does by hand that Claude could
  do, and each question that asks him something technical. A permission
  prompt for a safe command counts, and so does a question about a merge
  that the merge policy already answers. He should only
  guide and decide about taste.
- **The loop.** Check that ideas move through it: radar and scout lines
  become lab rows, and won labs become build rows. Look for lines that sit
  for weeks.
- **The guide.** Check that the wiki page tells Mikey the truth about how
  things work now.

## 3. Report and ask

Give Mikey one short list, worst first. For each finding, say what is
wrong, why it matters to him, and the fix that you recommend, in plain
words. Then ask which ones to do. Ask before you delete or move a file.

## 4. Make the changes

- Change Broken Friends first, then Ballad Falls, then Bent Fables, then
  the hub. Use the same names and the same shape in each. If the change is
  to a shared piece, change its copy in `shared/` too.
- Land each change the way its repo does it. Broken Friends pushes to
  `main`, and so does Bent Fables. Ballad Falls opens a PR and merges it
  when CI is green. The hub
  pushes pages to `main`, but changes to `_tools/`, `.github/` or `.claude/`
  go in a PR.
- Run each repo's checks, and `drift.py`, before you push. After you change
  a skill, test it
  in a fresh session (for example, `/cycle` once).
- If Mikey agrees to a change of a rule, write it as a decision with his
  name and the date.
- Update the wiki page `wiki/How Mikey works with the projects.md` when a
  command, a skill or a rule that it describes changes.

## 5. End

1. Remove the worktrees that you made, when they are clean and on `main`
   (the `/hygiene` rule). Leave the worktrees of other sessions alone.
2. Update the memory of `~/dev` (the `workflow-skill-map` note) with what
   changed.
3. Give the summary: what changed, where (commits and PRs), what is left,
   and **Weak spots**. Write it in plain words (about 80% Simplified
   Technical English).
