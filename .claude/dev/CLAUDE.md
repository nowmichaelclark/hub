# For Claude Code sessions in ~/dev

`~/dev` holds Mikey's four repos: `brokenfriends` (a 3D game), `balladfalls`
(a browser loop machine), `bentfables` (cutout animations for YouTube) and `hub` (his Workshop Wiki in `hub/wiki/`, and the shared skills and tools). It is not a repo.

`~/dev/moose` is not a project. It is the guide to Mikey's laptop
(`AGENTS.md`), how he works with Claude in every folder
(`WORKING-WITH-MIKEY.md`), and the laptop's skills. It is a local git repo
with no GitHub copy.

- A session here is about how the projects work together: the shared
  skills, the rules and the weekly radar. Start it with `/workflow`
  (`.claude/skills/workflow/SKILL.md`), or `/workflow <topic>`.
- Work on the game or the app happens in a session opened in that repo,
  with its own `CLAUDE.md` (in Ballad Falls, `AGENTS.md`).
- `tools/` holds the tools that work across the projects. Look there
  first (`tools/README.md`). `tools/status.py` shows what is next and what
  waits on Mikey in every project.
- Mikey's guide to the workflow is the wiki page
  `hub/wiki/How Mikey works with the projects.md`.
- Ask before you delete or move a file. Mikey is on a usage-limited plan:
  keep the session to one theme, and warn him before anything long.
- Do not change a repo that is not on a clean `main`. Another session may be
  at work there.
- This folder is not in git. This file, the skill in
  `.claude/skills/workflow/` and `tools/` are links to the hub repo, in
  `hub/.claude/dev/`. An edit here changes the hub copy: commit it there in
  a pull request.
