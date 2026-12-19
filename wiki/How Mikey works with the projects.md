# How Mikey works with the projects

**How Mikey works with the projects** is the way he and Claude Code work on [[Ballad Falls]], [[Broken Friends]], Bent Fables and this wiki. As of December 2026, the three projects and this wiki share one workflow. Each job runs in its own Claude Code session, which starts from a ready-made procedure called a skill. Mikey says what he wants and how it feels or sounds. Claude writes the code and the docs, and asks him before it deletes or moves anything.

## Where to open a session

A session that works in one repo opens in that repo's folder: `~/dev/brokenfriends`, `~/dev/balladfalls`, `~/dev/bentfables` or `~/dev/hub`. Claude then reads the repo's own rules by itself, from `CLAUDE.md` (in Ballad Falls, `AGENTS.md`). A session that changes how all the projects work opens in `~/dev` instead, and starts with `/workflow`. That covers the shared skills, the rules, the radar and this page. Claude's saved notes about the joint work load only there.

Each session does one job, and the next job gets a new session. This keeps each session short, which is the best way to save usage. A session never needs a slash command. A command only loads a skill, which is a written procedure for a kind of work.

## Choosing what to do

The `/cycle` command answers one question: what comes next? It reads the project's status file and names the next session type. It does no work itself, and a day does not have to start with it.

- If Mikey does not know what is next, he types `/cycle`, then the command that it names.
- If he knows what he wants, he types that command directly, for example `/fix the camera goes through the ground` or `/build S-163`.
- For one piece of work, he says "Run S-163" in Broken Friends or "Run item 75" in Ballad Falls.

## Session types

Broken Friends and Ballad Falls have the same session types, and Broken Friends also has a speed session. Only Mikey can start a session type, or the `/cycle start` conductor that he started. The table lists each command, what it does and when it runs.

| Command | What it does | When it runs |
|---|---|---|
| `/cycle` | Names the next session type; `/cycle start` (or "continue the queue") keeps two or three running until Mikey stops it | When Mikey is not sure, or wants the queue worked through |
| `/build` | Builds the ready work; `/build S-163` or `/build 75` builds one piece | Most days |
| `/fix` | Finds a bug, shows it, fixes the cause and adds a check; `/fix` can take the bug in Mikey's words | At any time |
| `/tune` | Turns what Mikey felt in a play, or heard in a listen, into new default values | After he plays or listens |
| `/hygiene` | Cleans the docs, tests, tools and old worktrees, and adds no features | After a few builds |
| `/research` | Researches a question and writes the answer in this wiki; `/research scout` looks for better ways to solve the hardest problems; `/research lab <idea>` tests one idea | Before new work, or while the cycle waits for Mikey |
| `/birdseye` | Looks at the whole project with Mikey: sorts the inbox, asks taste questions and plans the next work | Every week, or after he plays or listens |
| `/speed` | Broken Friends only: measures frame time on the Intel laptop and cuts it | After a wave of builds |

Three helper skills exist as well. Claude uses them by itself when the work needs them, and Mikey can also type them. `/finish` ends a piece of work with the checks, the status file, and the commit and push or pull request. `/verify` checks claims marked `[unverified]` against real sources. `/plain-style` holds the writing style and a scanner for long sentences. The wiki has no session types. In the wiki, Mikey just talks to Claude, or uses `/write-article`.

## Workflow sessions

The `/workflow` command, typed in a session opened in `~/dev`, looks after the workflow itself. It runs on Opus. It checks the four repos and their checks, the cost of each session type, the recent Weak spots, the inboxes and the radar. It compares the shared skills across the repos, finds what has drifted, what is out of date and what Mikey still does by hand. Then it gives Mikey a short list of problems, worst first, each with a recommended fix, and makes the changes that he picks. `~/dev/tools/drift.py` finds where a repo drifted from the shared standards, which the hub keeps in `.claude/dev/shared/` ([[Shared standards and drift|Hub/Shared standards and drift]]). Changes go to Broken Friends first, then Ballad Falls, then Bent Fables, then the hub. `/workflow research` or `/workflow usage` looks at one topic only. A good rhythm is one `/workflow` session every few weeks, or when something about the way of working feels wrong. [[Workflow sessions|Hub/Workflow sessions]] has the full guide.

`~/dev` is not a repo. Its `CLAUDE.md`, the skill and the shared tools live in the [[Hub]] repo, which also holds this wiki, in `.claude/dev/`, and `~/dev` links to them. That folder's README has the steps to make the links on a new computer.

## Several sessions at once

As of November 2026, `/cycle start` turns a session into the conductor. The conductor is the session that starts the other sessions, sends each one "go" and sees that their pull requests merge. Mikey can also just say "continue the queue" or "keep going". He can name the types, as in `/cycle start fix research`. The conductor picks the next job and one or two others that can safely run beside it. It starts each one as a fresh session with the right model, checks each result itself, and reports. It works only in the Claude desktop app.

The app lets the conductor start a session only on a turn that Mikey began, not on a turn that a session's note or a background timer began. So the conductor starts every session of the run at once, on Mikey's turn. The sessions that come later reply "Waiting for the conductor's go" and do nothing more. When the session before one of them ends, the conductor sends it "go". It then takes the latest `main` and begins.

- Two sessions run at once when one of them is heavy (it builds, renders or runs the game: `/build`, `/fix`, `/tune`, `/paint` or a `/research lab`). Three run at once when all are light.
- At most one of them changes code: `/build`, `/fix` or `/tune`.
- `/research` and `/hygiene` can run beside it. Hygiene then stays out of the code.
- `/speed` and `/birdseye` always run alone.
- No two sessions change the same files.

The conductor wakes at least every 15 minutes and looks at each session. A session can stop on a permission prompt, and a prompt does not show in the session's text, so the conductor cannot see it. Sometimes a session shows no new commit, no changed file and no running process for about 15 minutes. Then the conductor tells Mikey at once that it probably waits on a prompt, and links the session. Mikey then answers the prompt in that session.

The conductor keeps going on its own. When a session ends and its result is good, it sends "go" to the next waiting one and tells Mikey in one line. When no session waits and ready work is left, it asks Mikey to say "keep going", and starts the next ones on his turn. It has no limit on the number of sessions, and runs until Mikey stops it. It holds back only when a session needs Mikey or a result is bad, and it stops by itself when no ready work is left. A session that runs alone waits until the others end. Each session uses usage, so three at once spend it three times as fast. The rule is R27 in Broken Friends' `plan/decisions.md`, and the decisions of 2026-11-29 to 2026-12-01 in Ballad Falls' `docs/DECISIONS.md`.

Two things only Mikey can do. Sometimes a new session fails with "Workspace requires trust approval". The conductor then tells him at once, and he presses "Try again", then "Trust workspace" in that session. And when Mikey makes an exception to a rule, such as "Merge now" on a pull request whose checks are not all green, he tells the conductor. The conductor does the step itself and writes his words in a comment on the pull request. It does not pass the order on, because a session refuses an approval that comes from another session.

### The wiki's own run

The hub has its own conductor, for the wiki (from December 2026). Mikey says `/cycle start` in a session of the hub, in the Claude app or in a cloud session on his phone. The conductor starts fresh cloud sessions, three at a time. Most write one article from [[Wanted articles|Background/Wanted articles]]. After every three articles, a link pass adds the links back to the new pages and keeps the Map page up to date. The conductor checks each page itself, wakes every 20 minutes, and keeps going until Mikey says stop. It copies the conductor of the two projects: it starts the whole run at once on Mikey's turn, and the later sessions wait for its go. The order of the work is in the hub's `plan/QUEUE.md`, ideas wait in `plan/inbox.md`, and Mikey's decisions are in `plan/decisions.md`. Mikey can name other topics at any time.

## What sessions can do without asking

As of December 2026, each repo, the hub too, has an allow list in `.claude/settings.json`. Sessions run these commands without a prompt: the repo's own checks and tests, and the Ballad Falls preview server. Git and GitHub commands that only read are on it, and so are commit, push and opening a pull request. A merge and a force push still ask Mikey. When a safe command still stops a session, a `/hygiene` session adds it to the list.

A session waits for CI in the background and does not end its turn while CI runs. It does not wait for a check that does not apply to its change. If CI passed on an earlier commit and the later commits change only docs, the session merges or moves on, and says why. A change to code still waits for its checks. The rule is R32 in Broken Friends, and the decisions of 2026-12-01 in Ballad Falls.

A session runs a failed check again once at most, and only when it can name the cause from the check's log: a network or runner fault, or a known noisy test that the project lists. A failure with no named cause is a bug to fix. A comment from Cloudflare's preview bot on a Ballad Falls pull request needs nothing, and the session answers it in one line.

## Models

Each session type sets its own model and effort, but only for the turn that the command starts. For a long session, Mikey also picks the model in the app's model menu. Opus suits building, fixing and planning (`/build`, `/fix`, `/birdseye`), and Sonnet suits the rest. The `/cycle` command shows the full table.

## Talking and brainstorming

A session can be plain conversation. Mikey opens it in the repo and types normally, because Claude already knows the project from the repo's rules. For a brainstorm, he says so and picks Opus: "Let's brainstorm how the bear could swim. No code yet. Ask me questions."

- "Add that to the inbox" keeps an idea until a `/birdseye` session sorts it.
- "Turn this into rows" (Broken Friends) or "into queue items" (Ballad Falls) turns a talk into planned work. A `/birdseye` session does the same.
- Plan mode, in the app's permission menu, lets Claude read and plan but change nothing until Mikey agrees.

## New skills

Every session makes skills, in the same way that it makes tools. When a session follows the same procedure of several steps for the second time, it writes the procedure as a skill, or adds it to the skill of that job. It does the same when Mikey corrects how a kind of job is done for the second time. The skill is `.claude/skills/<name>/SKILL.md`, and the session runs the project's doc check and names the skill in its summary. `/hygiene` keeps the skills true. Mikey can also ask for one: "Make a skill that does X. Use it when Y." The rule is R29 in Broken Friends, and a decision of 2026-11-30 in Ballad Falls. A skill for one repo is made in that repo. A skill for all repos is made from `~/dev`, with the same name in each repo. It goes to Broken Friends first, then Ballad Falls, then the wiki. A fresh session that types the new command once is the test.

## Research

A `/research` session answers a question that Mikey or the plan gives it. Examples are `/research cheaper cave light on integrated GPUs` and `/research new synthesis methods for warm pads`. It reads papers, documentation and open-source code. It writes what it learns in this wiki, and keeps in the repo only the result that the work needs.

Research looks for what is new as well as what is settled. It goes to where news first appears: releases, merged changes and new papers. It dates each fact. A new fact stays marked `[unverified]` until a test in the repo shows that it works. Background articles in this wiki use settled sources only.

A weekly radar also runs in the cloud, every Monday at 09:00 Bangkok time. It checks the last seven days. For Broken Friends, it looks at Godot and its betas, godot-rust, Terrain3D, the Rust crates that the game uses, and new graphics papers. For Ballad Falls, it looks at [[Web Audio|Background/Web Audio API]], browser release notes, [[WebAssembly|Background/WebAssembly]], Rust's WebAssembly target and new audio papers. It writes up to eight dated lines in each project's inbox and changes no code.

Scout mode is research with no question. Mikey starts it with `/research scout`, or with an area, such as `/research scout water` or `/research scout reverb`. The session finds the project's hardest problems in the plan, the known issues and the latest Weak spots. Then it sends one helper for each problem to look widely: new papers, other games or synths, open-source code, math from other fields, and engine or platform features that the project does not use yet. It compares each candidate with how the project does it now. It keeps the five best for their cost, each with one cheap test, and writes them as dated "Scout" lines in the inbox.

Lab mode tests one idea with an experiment, started with `/research lab <idea>`. The idea can be a scout line, or Mikey's own. The session states what should get better, measures how the project does it now, and builds the smallest prototype that tests the idea. In Broken Friends, the prototype goes on a throwaway branch. In Ballad Falls, it is a sketch on the core. The session measures the prototype the same way and decides if the idea wins or loses. The result goes in the wiki under the project's Experiments page either way, so that nobody tries the same idea twice. This is how Claude finds ways that are new to the projects, by testing them on their own data and budget. Speed results count only from Mikey's laptop, and sound results need Mikey's ears.

### The idea loop

Claude finds, judges and tests ideas itself, and Mikey only decides. The loop has five steps:

1. The weekly radar and `/research scout` put dated "Radar" and "Scout" lines in the inbox. Some are from sources, and some are Claude's own ideas, marked "own idea".
2. A `/birdseye` session judges those lines and picks the best one to three. For each, it asks Mikey one plain question: what it makes better, what it costs, and its recommendation. Mikey never has to design a test.
3. A yes becomes a Research row or item named "Lab:". The `/cycle` and `/cycle start` commands then run it like any other work, often beside a build.
4. A plain `/research lab`, with no idea given, takes the next "Lab:" row, or the best scout line.
5. A lab that wins comes back to `/birdseye` as a proposal for a build, in the same plain words.

When there are no ideas and the last scout is more than four weeks old, `/birdseye` plans a new scout by itself.

Nothing that research finds goes into a project by itself. A finding becomes work only when a `/birdseye` session plans it and a `/build` session does it. A version upgrade also gets a measurement before and after.

## Where things are

The two projects keep the same kinds of file in different places. The table pairs them.

| What | Broken Friends | Ballad Falls | Bent Fables | Hub |
|---|---|---|---|---|
| What is next | `plan/QUEUE.md`, "Next session" | `docs/QUEUE.md`, "Next session" | `plan/QUEUE.md`, "Next session" | `plan/QUEUE.md`, "Next session" |
| The full text of the work | `plan/rows.md` | `docs/QUEUE.md` | `plan/rows.md` | `plan/QUEUE.md` |
| Ideas for later | `plan/inbox.md` | `docs/inbox.md` | `plan/inbox.md` | `plan/inbox.md` |
| Mikey's decisions | `plan/decisions.md` | `docs/DECISIONS.md` | `plan/decisions.md` | `plan/decisions.md` |
| What waits for Mikey | `plan/QUEUE.md`, "Waits on Mikey" (the steps in `plan/sessions/play.md`) | `docs/QUEUE.md`, "Waits on Mikey" (the steps in `docs/notes/for-mikey.md`) | `plan/QUEUE.md`, "Waits on Mikey" | `plan/QUEUE.md`, "Waits on Mikey" |
| Ideas Mikey said no to | `plan/decisions.md`, "Decided against" | `ROADMAP.md`, "Decided against" | `plan/decisions.md`, "Decided against" | none yet |
| Tools Mikey can run himself, with no AI | `plan/sessions/play.md`, "Tools you can run" | `docs/notes/for-mikey.md`, "Tools you can run" | `tools/README.md` | `.claude/dev/tools/README.md` (the tools for all the projects) |
| How the build works now | `game/README.md` and `game/systems/` | `docs/README.md`, the map of the docs | `plan/tech.md` | `_tools/build.py` |
| How a change lands | pushed to `main` | a pull request that merges when every check that applies passes | pushed to `main` | pages pushed to `main`; `_tools/`, `.github/` and `.claude/` in a pull request |

Bent Fables (from December 2026) makes black and white cutout animations for YouTube, with music from the Ballad Falls core. Later, Broken Friends uses the same files for its cutscenes. It keeps the same files as Broken Friends, in `plan/`, and pushes to `main`. As of December 2026, it has the same ten skills as the other projects: `cycle`, `build`, `fix`, `tune`, `hygiene`, `research`, `birdseye`, `finish`, `plain-style` and `verify`. `/cycle start` works there, with two sessions at most. Mikey watches each video and says how it feels, and `/tune` turns that into changes, as he plays and listens in the other projects.

In this wiki, pages go straight to `main`. Changes to `_tools/`, `.github/` or `.claude/` go in a pull request.

## Habits

- Mikey talks about feel and taste, such as "the swim feels floaty". Claude turns that into numbers.
- Every session ends with "Weak spots", the honest list of what is still shaky. Mikey reads it.
- Mikey does not edit files. He says what he wants, and Claude makes the change.
- Tools run with no AI and no usage. `~/dev/tools/status.py`, typed in any terminal, shows what is next and what waits on Mikey in every project. Claude makes a tool when it does a check the second time, and lists the ones that Mikey can use too, with the exact command.
- If a session stops with a question or a permission prompt, Mikey answers it in that session.
- A change to how the projects work, such as a skill, a rule or this page, is a `~/dev` session.
