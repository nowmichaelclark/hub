# ~/dev/tools: tools for all the projects

These tools work across Broken Friends, Ballad Falls, Bent Fables and the wiki. Mikey
and Claude both run them, with no AI and no usage. `~/dev/tools` is a link
to this folder (`../README.md` has the steps).

A tool for one project stays in that project's `tools/`, because CI and
cloud sessions see only one repo. Only a tool that needs more than one repo
goes here.

| Tool | Use it to | Run | Limits |
|---|---|---|---|
| Status | See what is next and what waits on Mikey, in every project | `~/dev/tools/status.py` (`--no-fetch`: offline) | Reads the docs as text. All four queues (`QUEUE.md`) have the same headings; a new layout can hide a section ("not found"). |
| Drift | Find where the repos drifted from the shared standards (`../shared/`) | `~/dev/tools/drift.py` (`--sections`: also list skill sections that differ) | Checks the scanner, allow lists, queue headings, talk rules, `wait-ci.sh`, the needed tools and skill model and effort. It does not compare the words of a skill. |

## Rules

- Look here first, before you check a thing in more than one repo by hand.
- If you do a cross-project check the second time, make it a tool here,
  and add its row.
- Use only Python 3 and git, so that it runs on a new computer. A tool
  only reads, unless its name says that it changes something.
- If a tool was wrong or weak, write that in its "Limits" cell.
- A tool goes in through a hub pull request, as `.claude/` changes do.
