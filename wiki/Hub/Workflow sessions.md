# Workflow sessions

A **workflow session** is a Claude Code session that looks after how Mikey's four repos work, not after the game, the app or the wiki pages. Mikey starts it with `/workflow` in a session opened in `~/dev`, the folder that holds the four repos. The session checks the repos' health, compares their shared skills and rules, gives Mikey a short list of problems, and makes the changes that he picks. The skill lives in the hub at `.claude/dev/skills/workflow/SKILL.md`, and `~/dev` links to it.

## When to run one

A good rhythm is one workflow session every few weeks, or when something about the way of working feels wrong. Day-to-day work happens in each repo's own sessions instead. `/workflow` with no topic does a full review. With a topic, such as `/workflow research` or `/workflow usage`, it looks at that topic only.

Only Mikey starts one: the skill does not load by itself. It runs on Opus at high effort. A full review reads all four repos, so the session warns Mikey before anything long, because he is on a usage-limited plan. It keeps to one theme.

## Where it runs

`~/dev` is not a repo. Its `CLAUDE.md`, the `/workflow` skill and the tools for all the projects are links into the hub's `.claude/dev/` folder. An edit made in `~/dev` changes the hub's copy, so it lands in a hub pull request. The skill that `~/dev` sees is the one on the branch that the hub clone has checked out, so that clone stays on `main`. The steps to make the links on a new computer are in `.claude/dev/README.md`.

A workflow session needs all four repos side by side, so it runs on Mikey's own computer, not in a cloud session that sees one repo.

## The five steps

### Get the facts

The session checks each fact itself and does not trust a summary. It runs `~/dev/tools/status.py` for an overview, fetches each repo, and pulls a repo only when it is on a clean `main`, because another session may be at work there. It runs the [[drift tool|Hub/Shared standards and drift]] and each repo's own checks, and looks at the last GitHub runs on `main`. It runs each project's cost report and notes a number that climbs. It reads the Weak spots of the last two weeks, the inboxes, the last runs of the weekly radar, the worktrees and the open pull requests.

### Compare and critique

The session looks at the repos from seven sides:

- **Drift:** the same job has the same skill name and shape in each repo. The drift tool checks what it can. For the rest, the session compares the pairs of files. A difference needs a project reason in `allowed.md`, or it is drift.
- **Truth:** each rule agrees with Mikey's decisions and with what the sessions really do.
- **Size:** which docs are near their limits, and how much each session type reads before it starts work.
- **Tools:** a check done by hand in more than one repo becomes a tool in `~/dev/tools`.
- **Mikey's load:** what he still does by hand, and each technical question he is asked. A permission prompt for a safe command counts. He should only guide and decide about taste.
- **The loop:** radar and scout ideas move on to lab tests, and won labs move on to builds, without sitting for weeks.
- **The guide:** the page [[How Mikey works with the projects]] tells the truth about how things work now.

### Report and ask

Mikey gets one short list, worst first. Each finding says what is wrong, why it matters to him and the fix the session recommends, in plain words. He picks which ones to do. The session asks before it deletes or moves a file.

### Make the changes

A change goes to Broken Friends first, then Ballad Falls, then Bent Fables, then the hub, with the same names and shape in each. A change to a shared piece also changes its standard copy in the hub. Each repo lands the change in its own way. Broken Friends and Bent Fables push to `main`. Ballad Falls merges a pull request when its checks pass. The hub pushes pages to `main`, but puts `_tools/`, `.github/` and `.claude/` changes in a pull request. The session runs each repo's checks and the drift tool before it pushes, and tests a changed skill in a fresh session. A rule that Mikey agrees to becomes a decision with his name and the date. The guide page changes when a command, skill or rule that it describes changes.

### End

The session removes the worktrees that it made, updates the `~/dev` memory note on what changed, and gives a summary of the changes, what is left, and the Weak spots.

## See also

- [[Shared standards and drift|Hub/Shared standards and drift]]
- [[How Mikey works with the projects]]
- [[Hub]]
