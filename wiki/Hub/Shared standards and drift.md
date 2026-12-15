# Shared standards and drift

The **shared standards** are the standard copies of the pieces that all four of Mikey's repos share. They are kept in the hub's `.claude/dev/shared/` folder. **Drift** is when a repo's copy of such a piece no longer matches the standard. The drift tool, `~/dev/tools/drift.py`, finds it. Both came in on December 11, 2026, with hub pull request #24.

## Why each repo keeps a copy

[[Ballad Falls]], [[Broken Friends]], [[Bent Fables]] and the [[Hub]] each keep their own copy of the shared skills and tools. The reason is that a GitHub check and a cloud session see only one repo at a time. A copy that lives only in the hub would be out of their reach. The cost of copies is that they drift apart: one repo gets a fix and the others do not. Before pull request #24, nothing showed where that had happened.

## The standard pieces

| File | What it is | Where the copies go |
|---|---|---|
| `scan.py` | The plain-style scanner, which flags long sentences, wordy phrases and semicolons in Markdown prose | `.claude/skills/plain-style/scan.py` in all four repos, unchanged |
| `allow-base.json` | The base allow list: the commands a session runs with no prompt, such as read-only git and GitHub commands, commit, push and opening a pull request. It also lists the force pushes that must still ask. | Each repo's `.claude/settings.json` holds these lines, plus the repo's own tools |
| `wait-ci-commit.sh` | Waits for the GitHub runs of a commit pushed to `main` | `tools/wait-ci.sh` in Broken Friends and Bent Fables |
| `wait-ci-pr.sh` | Waits for the checks that a merge needs on a pull request | `tools/wait-ci.sh` in Ballad Falls |
| `allowed.md` | The differences that have a project reason | read by the drift tool only |

Two forms of `wait-ci.sh` exist because the repos land a change in two ways. Broken Friends and Bent Fables push to `main`, so a session waits for the commit's runs. Ballad Falls lands every change through a pull request, because a push to `main` deploys its website, so a session waits for the pull request's checks. Both scripts are meant to run in the background, so that the session wakes when the checks end.

The rules for how Claude talks to Mikey are not a file in the folder. Each project keeps them in its own rules file (`CLAUDE.md`, or `AGENTS.md` in Ballad Falls), worded for its own work. The standard there is that the four rules are present, not that the words match.

## What the drift tool checks

The drift tool only reads, needs only Python 3, and runs from any terminal. It checks seven things:

1. The plain-style scanner is the same file in every repo.
2. Each allow list holds the base allow list and the base ask list.
3. Each queue file has the headings Phase, Next session and Waits on Mikey.
4. Each project's rules for talking to Mikey have the four rules.
5. Each project's `tools/wait-ci.sh` has the same code lines as the shared form for how that repo lands a change. Comment lines may differ.
6. Each project has its doc size check, its cost report and a GitHub workflow that runs on a push or a pull request.
7. Skills with the same name have the same model and effort in every repo.

It prints "No drift" and exits with 0, or it lists each drift and exits with 1. With `--sections`, it also lists the sections that one copy of a skill has and another lacks. It shows these as information and does not count them as drift.

The tool does not compare the words of a skill. Two copies of `/build` can say different things and still pass. That part is left to a [[workflow session|Hub/Workflow sessions]], which reads and compares the pairs. When pull request #24 merged, the tool found no drift in the four repos. Its `--sections` list showed, though, that `/build`, `/fix`, `/tune` and `/hygiene` differ a lot between Broken Friends and Ballad Falls.

## Differences that are allowed

Some differences are on purpose. `allowed.md` lists them, each with its reason, and the tool does not report a difference whose key is listed there. As of December 2026, the reasons are these:

- Ballad Falls uses `AGENTS.md`, keeps its docs in `docs/` and lands by pull request, because a push to `main` deploys the site.
- `/verify` names each repo's own paths and pinned versions.
- The hub's `/plain-style` and `/verify` follow the wiki's [[Writing guide|Wiki/Writing guide]].
- `/speed` belongs to Broken Friends, and `/paint` to Ballad Falls.
- Bent Fables copies a shared skill, with the same name, when it needs one. A shared skill that it does not have yet is not drift.
- The sections inside a skill differ by project.

## How to change a standard

1. Change the file in `.claude/dev/shared/`, in a hub pull request.
2. Copy it to each repo, in the way that repo lands a change.
3. Run `~/dev/tools/drift.py` until it says "No drift".

A change to a shared piece goes to Broken Friends first, then Ballad Falls, then Bent Fables, then the hub. A new difference that has a reason goes in `allowed.md`, with that reason. Any other difference is drift, and it gets fixed.

## See also

- [[Workflow sessions|Hub/Workflow sessions]]
- [[How Mikey works with the projects]]
