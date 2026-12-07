#!/usr/bin/env python3
"""The conductor's check of a finished article, on the latest origin/main.

Usage: python3 .claude/skills/cycle/check_page.py "Background/Page title" [more pages]

For each page it reports: that the page is on origin/main, its size, its
wiki links, its See also entries that repeat a body link, its Wanted line
(ticked or not), and the HTTP status of each web link in References.
It then runs _tools/check.py once. It only reads; it changes nothing.
A status other than 200 is not proof of a bad source: some sites block
scripts (403 from a bot check) or time out from the cloud. Open those
by hand, or name them in the report.
"""
import re
import subprocess
import sys
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
WANTED = "wiki/Background/Wanted articles.md"
LINK = re.compile(r"\[\[([^\]\n]+?)\]\]")
URL = re.compile(r"https?://[^\s)>\]]+")


def git(*args):
    return subprocess.run(["git", "-C", str(ROOT), *args], capture_output=True, text=True).stdout


def status(url):
    req = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0 (wiki link check)"})
    try:
        with urllib.request.urlopen(req, timeout=20) as r:
            return str(r.status)
    except urllib.error.HTTPError as e:
        return str(e.code)
    except Exception as e:  # timeouts, TLS and DNS errors
        return type(e).__name__


def targets(text):
    return {m.split("|")[-1].strip() for m in LINK.findall(text)}


def main(pages):
    git("fetch", "-q", "origin")
    wanted = git("show", f"origin/main:{WANTED}")
    for page in pages:
        path = f"wiki/{page}.md"
        text = git("show", f"origin/main:{path}")
        print(f"== {page}")
        if not text:
            print("   NOT on origin/main")
            continue
        body, _, rest = text.partition("## See also")
        see_also, _, refs = rest.partition("## References")
        if not refs:
            body, _, refs = text.partition("## References")
        print(f"   {len(text.encode())} bytes, {len(LINK.findall(text))} wiki links")
        dup = targets(body) & targets(see_also)
        print(f"   See also: {'none' if not see_also else len(targets(see_also))}"
              + (f", repeats body links: {sorted(dup)}" if dup else ""))
        line = next((l for l in wanted.splitlines() if f"[[{page}]]" in l or f"|{page}]]" in l), "")
        print(f"   Wanted line: {'ticked' if line.startswith('- [x]') else 'NOT found or not ticked'}")
        for url in URL.findall(refs):
            print(f"   {status(url):>6} {url}")
    result = subprocess.run([sys.executable, str(ROOT / "_tools/check.py")], capture_output=True, text=True)
    print("check.py (working tree):", (result.stdout or result.stderr).strip().splitlines()[-1:])


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    main(sys.argv[1:])
