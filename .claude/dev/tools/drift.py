#!/usr/bin/env python3
"""Find where the four repos drifted apart. It only reads.

  ~/dev/tools/drift.py               check every repo
  ~/dev/tools/drift.py --dev DIR     the folder that holds the repos
  ~/dev/tools/drift.py --sections    also list the "## " sections that one
                                     copy of a skill has and another lacks

The standards are in hub/.claude/dev/shared/ (its README.md says what each
file is). A difference with a project reason is listed in
shared/allowed.md, and this tool does not report it.

It checks:
1. The plain-style scanner is the same file in every repo.
2. Each allow list (.claude/settings.json) holds the base list.
3. Each queue has the headings Phase, Next session and Waits on Mikey.
4. Each project's rules for talking to Mikey have the four rules.
5. tools/wait-ci.sh is the shared form for how the repo lands a change.
6. Each project has its doc size check, cost report and CI.
7. Skills with the same name have the same model and effort.

Exit: 0 no drift, 1 drift found. Needs only Python 3.
"""

import argparse
import json
import re
import sys
from pathlib import Path

REPOS = ["brokenfriends", "balladfalls", "bentfables", "hub"]
PROJECTS = ["brokenfriends", "balladfalls", "bentfables"]
QUEUES = {"brokenfriends": "plan/QUEUE.md", "balladfalls": "docs/QUEUE.md",
          "bentfables": "plan/QUEUE.md", "hub": "plan/QUEUE.md"}
RULES_FILE = {"brokenfriends": "CLAUDE.md", "balladfalls": "AGENTS.md",
              "bentfables": "CLAUDE.md"}
# How each repo lands a change: a push to main waits for the commit's runs,
# a PR waits for the PR's checks.
WAIT_FORM = {"brokenfriends": "commit", "bentfables": "commit", "balladfalls": "pr"}
QUEUE_HEADINGS = ["Phase", "Next session", "Waits on Mikey"]
# Each project's rules start with these words. The rest of each rule names
# the project's own words (feel or listening, row or item).
TALK_RULES = [r"\*\*Ask Mikey only about ", r"\*\*Report facts that you checked\.",
              r"is not a weak\s+spot\.", r"\*\*If you cannot tell if "]
NEEDS = {
    "doc size check": ["tools/check-docs.py", "tools/check-docs.mjs"],
    "cost report": ["tools/workflow-cost.py"],
}


def read(path):
    try:
        return path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError):
        return None


def code_lines(text):
    """The lines that do something: no comment lines, no blank lines."""
    return [l for l in text.splitlines() if l.strip() and not l.lstrip().startswith("#")]


def frontmatter(text):
    m = re.match(r"---\n(.*?)\n---\n", text or "", re.S)
    return dict(re.findall(r"^([A-Za-z-]+):\s*(.*)$", m.group(1), re.M)) if m else {}


def main():
    here = Path(__file__).resolve().parent
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--dev", type=Path, help="the folder that holds the repos")
    ap.add_argument("--sections", action="store_true", help="list skill sections that differ")
    args = ap.parse_args()
    dev = args.dev or Path(sys.argv[0]).absolute().parent.parent
    shared = here.parent / "shared"
    allowed_text = read(shared / "allowed.md") or ""
    allowed = set(re.findall(r"^- `([^`]+)`", allowed_text, re.M))

    found = []

    def report(key, text):
        if key not in allowed:
            found.append(f"{key}: {text}")

    repos = {name: dev / name for name in REPOS if (dev / name / ".git").exists()}
    for name in REPOS:
        if name not in repos:
            print(f"{name}: not found in {dev}, skipped")

    # 1. The scanner.
    scan = read(shared / "scan.py")
    for name, repo in repos.items():
        if read(repo / ".claude/skills/plain-style/scan.py") != scan:
            report(f"{name} scan.py", "differs from shared/scan.py")

    # 2. The allow lists.
    base = json.loads(read(shared / "allow-base.json"))
    for name, repo in repos.items():
        text = read(repo / ".claude/settings.json")
        if text is None:
            report(f"{name} settings.json", "no .claude/settings.json")
            continue
        perms = json.loads(text).get("permissions", {})
        for kind in ("allow", "ask"):
            missing = [r for r in base[kind] if r not in perms.get(kind, [])]
            if missing:
                report(f"{name} {kind} list", "lacks " + ", ".join(missing))

    # 3. The queues.
    for name, repo in repos.items():
        text = read(repo / QUEUES[name]) or ""
        heads = [l.lstrip("#").strip() for l in text.splitlines() if l.startswith("## ")]
        for h in QUEUE_HEADINGS:
            if not any(x.startswith(h) for x in heads):
                report(f"{name} queue", f"{QUEUES[name]} has no '## {h}' heading")

    # 4. The rules for talking to Mikey.
    for name in PROJECTS:
        if name not in repos:
            continue
        text = read(repos[name] / RULES_FILE[name]) or ""
        m = re.search(r"^## How Claude talks to Mikey\n(.*?)(?=^## )", text, re.S | re.M)
        if not m:
            report(f"{name} talk rules", f"{RULES_FILE[name]} has no 'How Claude talks to Mikey'")
            continue
        for rule in TALK_RULES:
            if not re.search(rule, m.group(1)):
                report(f"{name} talk rules", f"no rule like /{rule}/")

    # 5. wait-ci.sh.
    for name, form in WAIT_FORM.items():
        if name not in repos:
            continue
        mine = read(repos[name] / "tools/wait-ci.sh")
        want = read(shared / f"wait-ci-{form}.sh")
        if mine is None:
            report(f"{name} wait-ci", "no tools/wait-ci.sh")
        elif code_lines(mine) != code_lines(want):
            report(f"{name} wait-ci", f"its code differs from shared/wait-ci-{form}.sh")

    # 6. What each project has.
    for name in PROJECTS:
        if name not in repos:
            continue
        for what, paths in NEEDS.items():
            if not any((repos[name] / p).exists() for p in paths):
                report(f"{name} {what}", "none of " + ", ".join(paths))
        flows = [read(f) or "" for f in (repos[name] / ".github/workflows").glob("*.yml")]
        if not any(re.search(r"^\s+(push|pull_request):", f, re.M) for f in flows):
            report(f"{name} CI", "no workflow that runs on a push or a PR")

    # 7. Skills with the same name.
    skills = {}
    for name, repo in repos.items():
        for f in sorted((repo / ".claude/skills").glob("*/SKILL.md")):
            skills.setdefault(f.parent.name, {})[name] = read(f)
    for skill, copies in sorted(skills.items()):
        if len(copies) < 2:
            continue
        for field in ("model", "effort"):
            values = {n: frontmatter(t).get(field, "-") for n, t in copies.items()}
            if len(set(values.values())) > 1:
                pairs = ", ".join(f"{n} {v}" for n, v in values.items())
                report(f"{skill} {field}", pairs)
        if args.sections:
            heads = {n: {l[3:].strip() for l in t.splitlines() if l.startswith("## ")}
                     for n, t in copies.items()}
            every = set().union(*heads.values())
            for h in sorted(every):
                have = [n for n in copies if h in heads[n]]
                if len(have) < len(copies):
                    print(f"  /{skill} '## {h}': only in {', '.join(have)}")

    if found:
        print(f"{len(found)} drift(s). Fix each one, or list it in shared/allowed.md with its reason:")
        for line in found:
            print("  " + line)
        return 1
    print(f"No drift in {len(repos)} repos.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
