# Hub

**Hub** is the GitHub repo `nowmichaelclark/hub`. It holds the Workshop Wiki, the tools that build the wiki's website, and the shared skills, standards and tools that keep Mikey's four repos in step. The other three repos are the projects [[Ballad Falls]], [[Broken Friends]] and [[Bent Fables]]. Hub has no app or game of its own. Its work is the wiki and the way the projects work.

- Code, pages and plans: <https://github.com/nowmichaelclark/hub>
- The website: <https://nowmichaelclark.github.io/hub/>

## What the repo holds

| Folder | What it holds |
|---|---|
| `wiki/` | The wiki pages, as Markdown in the Otterwiki layout. This page is one of them. |
| `_tools/` | The site builder, the Discord export, the Listen audio, the page checks and the Otterwiki editor setup. `_tools/build.py` says how they fit together. |
| `.claude/skills/` | The hub's own skills: `cycle`, `write-article`, `verify`, `finish` and `plain-style`. |
| `.claude/dev/` | The files that `~/dev` links to: the `~/dev` rules, the `/workflow` skill, the tools for all the projects and the shared standards. |
| `plan/` | The hub's queue, inbox and decisions, in the same layout as the projects. |
| `.github/workflows/` | The site build on each push to `main`, and the page check on each pull request. |

The wiki half is described in [[How this wiki works|Wiki/How this wiki works]]. The workflow half is in [[How Mikey works with the projects]], and in the two subpages below.

## How it started

The repo started on November 1, 2026, as the `wiki` repo, with the first pages, the site builder, the Discord export and the Listen audio. On November 30, 2026, it became `nowmichaelclark/hub` (pull request #12). The pages moved from the top of the repo into `wiki/`, and the `~/dev` files stayed in `.claude/dev/`. So the hub is the only home of the wiki, and there is no second wiki repo to keep up.

In December 2026 the hub became a fourth repo in the shared setup, beside the three projects. On December 6, Mikey decided that it gets its own `/cycle start`, copied from the projects (decision H1 in `plan/decisions.md`). On December 11, pull request #24 added the shared standards and the drift tool. Pull request #25 made American English the rule for Claude's own text (decision H4).

## How a change lands

A wiki page can go straight to `main`. A change to `_tools/`, `.github/` or `.claude/` goes in a pull request, and the Check workflow runs `_tools/check.py` on it before the merge. Every push to `main` rebuilds the website and any Listen audio whose text changed.

## Subpages

- [[Shared standards and drift|Hub/Shared standards and drift]]: the standard copy of each shared piece, how to change one, and what the drift tool checks.
- [[Workflow sessions|Hub/Workflow sessions]]: the `/workflow` session that looks after how the four repos work together.
- [[Expert guide to procedural generation|Hub/Expert guide to procedural generation]]: what to read before a session designs, changes or judges a generator in any of the programs.

## See also

- [[How Mikey works with the projects]]
- [[How this wiki works|Wiki/How this wiki works]]
- [[Writing guide|Wiki/Writing guide]]
