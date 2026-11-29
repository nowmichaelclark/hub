"""Checks to run before pushing. Standard library only: python3 _tools/check.py

Reports broken links (Otterwiki matches page names case by case), pages with no
title, background articles that use things the Discord export can't carry, and
faults in the Claude skills (.claude/skills/<name>/SKILL.md): no frontmatter,
a name that is not the folder name, no description, a size over the limit, or a
repo path in backticks that does not exist.
Exits 1 when there is something to fix. With --github it prints GitHub
annotations instead and always exits 0, so a warning never blocks the site.
"""
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from wikilib import MDLINK_RE, ROOT, WIKILINK_RE, discover, link_target, strip_code, wikilink_parts  # noqa: E402

GITHUB = "--github" in sys.argv
SKILL_LIMIT = 6500  # bytes for one SKILL.md; the projects use 6 KB
SKILL_PATH_RE = re.compile(r"`((?:\.claude|_tools|Wiki|Background|Ballad Falls|Broken Friends)/[^`\n]*?\.(?:md|py|json))`")


def check_skills(report_file):
    """Frontmatter, name = folder, description, size, and the repo paths a skill names."""
    for skill in sorted((ROOT / ".claude" / "skills").glob("*/SKILL.md")):
        rel = skill.relative_to(ROOT).as_posix()
        text = skill.read_text(encoding="utf-8")
        m = re.match(r"---\n(.*?)\n---\n", text, re.S)
        if not m:
            report_file(rel, 1, "skill has no frontmatter")
            continue
        fm = dict(re.findall(r"^([A-Za-z-]+):\s*(.*)$", m.group(1), re.M))
        if fm.get("name") != skill.parent.name:
            report_file(rel, 2, f"skill name '{fm.get('name')}' is not the folder name '{skill.parent.name}'")
        if not fm.get("description", "").strip():
            report_file(rel, 2, "skill has no description")
        if len(text.encode("utf-8")) > SKILL_LIMIT:
            report_file(rel, 1, f"skill is over {SKILL_LIMIT} bytes; move reference text to a file beside it")
        for n, line in enumerate(text.split("\n"), 1):
            for pm in SKILL_PATH_RE.finditer(line):
                if not (ROOT / pm.group(1)).exists():
                    report_file(rel, n, f"skill names a path that does not exist: '{pm.group(1)}'")


def main():
    pages = discover()
    exact = {p.path for p in pages}
    lower = {p.path.lower(): p.path for p in pages}
    problems = []

    def report(page, line, msg):
        problems.append((page.file.relative_to(ROOT).as_posix(), line, msg))

    for page in pages:
        text = strip_code(page.text)
        if not re.search(r"^#\s+\S", text, re.M):
            report(page, 1, "no '# Title' line")
        for n, line in enumerate(text.split("\n"), 1):
            links = [wikilink_parts(m.group(1))[1] for m in WIKILINK_RE.finditer(line)]
            links += [m.group(3) for m in MDLINK_RE.finditer(line)
                      if m.group(3).startswith("/") and not m.group(3).startswith(("//", "/-/"))]
            for raw in links:
                path, _ = link_target(raw if raw.startswith("/") else "/" + raw)
                if re.search(r"/a/[^/]+$", path):
                    path = path.rsplit("/a/", 1)[0]
                if not path or path in exact or path == "Home":
                    continue
                if path.lower() in lower:
                    report(page, n, f"link '{raw}' has the wrong case; the page is '{lower[path.lower()]}'")
                else:
                    report(page, n, f"link to a page that doesn't exist: '{raw}'")
        if page.path.startswith("Background/") and page.path != "Background/Wanted articles":
            if re.search(r"^ {0,3}(```|~~~)\s*mermaid", page.text, re.M):
                report(page, 1, "background article has a Mermaid diagram; Discord can't show it (use a plain-text figure)")
            if re.search(r"<[a-zA-Z][^>]*>", text):
                report(page, 1, "background article has HTML tags; Discord can't show them")
            if re.search(r"!\[[^\]]*\]\(", text):
                report(page, 1, "background article has an image; the Discord export drops it")
        words = len(re.findall(r"\w+", text))
        if words > 3000 and not page.path.startswith("Wiki/") and page.path != "Background/Wanted articles":
            report(page, 1, f"{words} words; consider splitting into subpages")

    check_skills(lambda f, line, msg: problems.append((f, line, msg)))

    for f, line, msg in problems:
        if GITHUB:
            print(f"::warning file={f},line={line}::{msg}")
        else:
            print(f"{f}:{line}: {msg}")
    if not problems:
        print(f"{len(pages)} pages, no problems")
    sys.exit(1 if problems and not GITHUB else 0)


if __name__ == "__main__":
    main()
