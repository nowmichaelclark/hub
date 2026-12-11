# The shared standards

Each repo keeps its own copy of the shared skills and tools, because CI and
cloud sessions see only one repo. This folder holds the standard version of
each shared piece. `~/dev/tools/drift.py` compares each repo with it.

| File | What it is | Copied to |
|---|---|---|
| `scan.py` | The plain-style scanner | `.claude/skills/plain-style/scan.py` in all four repos, unchanged |
| `allow-base.json` | The base allow list and the force-push ask list | Each repo's `.claude/settings.json` holds these lines, plus its own tools |
| `wait-ci-commit.sh` | Waits for the runs of a commit pushed to `main` | `tools/wait-ci.sh` in Broken Friends and Bent Fables |
| `wait-ci-pr.sh` | Waits for the checks of a PR | `tools/wait-ci.sh` in Ballad Falls |
| `allowed.md` | The differences that have a project reason | Read by `drift.py` |

The rules for talking to Mikey are in each project's `CLAUDE.md` (Ballad
Falls: `AGENTS.md`), under "How Claude talks to Mikey". Each project words
them for its own work, so `drift.py` checks that the four rules are there,
not that the words match.

## How to change a standard

1. Change the file here, in a hub pull request.
2. Copy it to each repo, each in the way that repo lands a change.
3. Run `~/dev/tools/drift.py`. It must say "No drift".

A copy may keep its own comment lines. `drift.py` compares only the code
lines of `wait-ci.sh`.
