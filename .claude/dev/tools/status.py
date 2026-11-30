#!/usr/bin/env python3
"""Show what is next and what waits on Mikey, in all the projects at once.

Run it from anywhere. It finds the repos next to this tool's link in
~/dev (or give the folder with --dev). It needs only Python 3 and git.
If the GitHub CLI (gh) is installed and signed in, it also lists the
open pull requests.

  ~/dev/tools/status.py              fetch, then show everything
  ~/dev/tools/status.py --no-fetch   do not ask GitHub for news (faster, offline)
  ~/dev/tools/status.py --dev DIR    the folder that holds the repos

It only reads. It changes no file and no branch.

For each repo it shows the branch, local changes, and how far the branch
is behind or ahead of GitHub. Then:
- Broken Friends: the next session and the play gate (plan/STATE.md,
  "Cycle"), and the play rows that are ready for Mikey.
- Ballad Falls: the open items of the queue (docs/QUEUE.md, "Status"),
  and the "At a glance" table of docs/notes/for-mikey.md.

Limits: it reads the docs as text, so a new layout of STATE.md, QUEUE.md
or for-mikey.md can hide a section. It then says "not found".
"""

import argparse
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

REPOS = ["brokenfriends", "balladfalls", "wiki"]
GITHUB_OWNER = "nowmichaelclark"


def run(args, cwd):
    """Run a command. Return its output, or None if it failed."""
    try:
        done = subprocess.run(args, cwd=cwd, capture_output=True, text=True, timeout=60)
    except (OSError, subprocess.TimeoutExpired):
        return None
    return done.stdout.strip() if done.returncode == 0 else None


def plain(text):
    """Remove Markdown marks that make a line hard to read in a terminal."""
    text = re.sub(r"\*\*|`", "", text)
    return re.sub(r"\[([^\]]+)\]\([^)]+\)", r"\1", text).strip()


def section(text, heading):
    """The lines under the first heading that starts with `heading`."""
    lines = text.splitlines()
    for i, line in enumerate(lines):
        if line.startswith("#") and line.lstrip("#").strip().startswith(heading):
            level = len(line) - len(line.lstrip("#"))
            out = []
            for nxt in lines[i + 1:]:
                if nxt.startswith("#") and len(nxt) - len(nxt.lstrip("#")) <= level:
                    break
                out.append(nxt)
            return out
    return None


def table_rows(lines):
    """The cells of each body row of the first Markdown table in `lines`."""
    rows = []
    for line in lines:
        if not line.startswith("|"):
            if rows:
                break
            continue
        cells = [plain(c) for c in line.strip().strip("|").split("|")]
        if all(set(c) <= set("-: ") for c in cells):
            continue
        rows.append(cells)
    return rows[1:]  # drop the header row


def git_state(repo, fetch):
    if fetch:
        run(["git", "fetch", "--quiet", "origin"], repo)
    branch = run(["git", "branch", "--show-current"], repo) or "(no branch)"
    changes = run(["git", "status", "--porcelain"], repo)
    count = len(changes.splitlines()) if changes else 0
    parts = [f"on {branch}"]
    parts.append(f"{count} changed files" if count else "clean")
    counts = run(["git", "rev-list", "--left-right", "--count", "HEAD...@{upstream}"], repo)
    if counts:
        ahead, behind = counts.split()
        if behind != "0":
            parts.append(f"{behind} behind GitHub")
        if ahead != "0":
            parts.append(f"{ahead} not pushed")
        if behind == ahead == "0":
            parts.append("up to date")
    return ", ".join(parts)


def read(repo, path):
    """The file as it is on origin/main, so another branch does not hide news."""
    text = run(["git", "show", f"origin/main:{path}"], repo)
    if text is None:
        file = repo / path
        text = file.read_text() if file.exists() else None
    return text


def broken_friends(repo):
    state = read(repo, "plan/STATE.md")
    if state is None:
        print("  plan/STATE.md not found")
        return
    cycle = section(state, "Cycle")
    if cycle is None:
        print("  Cycle: not found")
    else:
        for line in cycle:
            if line.startswith("- "):
                print("  " + plain(line[2:]))
    plays = section(state, "Mikey plays")
    ready = [r for r in table_rows(plays or []) if "ready" in r[-1].lower()]
    print("  Waits on you (play rows):")
    for row in ready:
        print(f"    {row[0]}: {row[1]}")
    if not ready:
        print("    nothing")


def ballad_falls(repo):
    queue = read(repo, "docs/QUEUE.md")
    status = section(queue, "Status") if queue else None
    if status is None:
        print("  Queue status: not found")
    else:
        print("  Queue:")
        for row in table_rows(status):
            if len(row) >= 5:
                print(f"    {row[0]}: {row[1]} ({row[2]}) - {row[4]}")
    notes = read(repo, "docs/notes/for-mikey.md")
    if notes is None:
        print("  docs/notes/for-mikey.md not found")
        return
    start = notes.find("**At a glance**")
    rows = table_rows(notes[start:].splitlines()) if start >= 0 else []
    print("  Waits on you (docs/notes/for-mikey.md):")
    for row in rows:
        extra = f" - holds {row[3]}" if len(row) > 3 and row[3] != "nothing" else ""
        print(f"    {row[0]} ({row[1]}){extra}")
    if not rows:
        print("    not found")


def pull_requests(name):
    if not shutil.which("gh"):
        return
    out = run(["gh", "api", f"repos/{GITHUB_OWNER}/{name}/pulls?state=open",
               "--jq", '.[] | "#\\(.number) \\(.title)\\(if .draft then " (draft)" else "" end)"'],
              Path.cwd())
    if out:
        print("  Open pull requests:")
        for line in out.splitlines():
            print("    " + line)


def main():
    here = Path(os.path.abspath(sys.argv[0])).parent.parent
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--no-fetch", action="store_true", help="do not fetch from GitHub")
    if not (here / "wiki").exists():
        here = Path.home() / "dev"
    parser.add_argument("--dev", type=Path, default=here, help="the folder that holds the repos")
    args = parser.parse_args()

    for name in REPOS:
        repo = args.dev / name
        print(f"\n{name}")
        if not (repo / ".git").exists():
            print(f"  not found at {repo}")
            continue
        print("  " + git_state(repo, not args.no_fetch))
        if name == "brokenfriends":
            broken_friends(repo)
        elif name == "balladfalls":
            ballad_falls(repo)
        pull_requests(name)
    print()


if __name__ == "__main__":
    main()
