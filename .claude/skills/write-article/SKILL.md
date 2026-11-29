---
name: write-article
description: Use when you write or change a page of the Workshop Wiki, a background article or a project article. Gives Claude's own way to research and write a page, the standard that the page must meet, the Otterwiki layout and the Wanted articles tick.
---

# Write an article

The wiki is Markdown in `~/dev/wiki`. Otterwiki edits it and GitHub Pages
publishes it. The projects' `research` skills send you here.

This is Claude's method. `Wiki/DeepSeek article guide.md` is DeepSeek's
method. Its five steps, prompts, fact counts, length limits and code-block
delivery work around a weaker model's limits. Do not follow them. Use the
guide only as a reference for what a finished background article looks
like (the list below). Do not move or change that guide: DeepSeek uses it.

## What a finished page must be

Every page follows `Wiki/Writing guide.md`. A background article also
meets the reader-facing parts of the DeepSeek guide:

- **Sources** (Part 2.1 to 2.3): reliable sources only. Wikipedia and other
  wikis are a map, never a source. Cite a page only for what you read on
  it. Use the page's normal public URL. Give a DOI or an ISBN only if the
  page shows it.
- **Citations and references** (Part 3): plain `[1]` markers after the
  punctuation, numbered by first use, a numbered References list.
- **Layout** (Part 4) and **article types** (Part 6): the title, a rule,
  a lead with no citations and an optional infobox. Then Contents (for four
  or more sections), the usual sections for the type, and References.
- **Style** (Part 5): neutral, plain, in your own words. Its word lists
  (5.3) and AI patterns (5.4) are good checks. Keep facts consistent (5.5).
- **Discord Markdown** (Part 8): no HTML, images, diagrams, footnotes,
  math markup or body links. `_tools/check.py` finds most of these.

Never invent a source, a link, a number or a quotation. If no page that you
read supports a fact, leave the fact out.

## Steps

1. **Scope.** Read the line in `Background/Wanted articles.md` or the
   request. Check that the page does not exist (`ls`, then
   `grep -ril "<subject>"`). If it exists, improve it. Read the English
   Wikipedia article as a map of what to cover and of its best sources.
2. **Research.** Search widely and read the sources in full with WebFetch.
   Prefer one strong source (a review, a standard textbook, the original
   paper, official documentation) to many weak ones. For a large subject,
   send subagents to research separate sections in parallel. Each one
   returns facts with their URLs and the passage that supports each fact.
   Keep these notes in your scratchpad, not in the wiki.
3. **Write.** Write as a clear expert who explains the subject to a
   newcomer. Let the subject decide the sections and the length. Cover what
   a reader needs, and stop. Keep a page to one subject and about 2,000
   words at most. Split a longer subject into subpages.
4. **Check with fresh eyes.** Give the finished page to a subagent that
   did not write it. Tell it to follow `.claude/skills/verify/SKILL.md`:
   open each reference and check each sentence that cites it. Fix what it
   finds. If you cannot use a subagent, run `/verify` yourself.
5. **Lay out the files** (Otterwiki):
   - The file is `Folder/Page title.md`, with the title in sentence case
     and the same case in the file name. The first line is `# Page title`.
   - Subpages go in a folder with the name of the parent page, next to it:
     `Ballad Falls.md` and `Ballad Falls/`.
   - Link with `[[Page title]]` or `[[shown text|Folder/Page title]]`. The
     case must match the file name.
   - An attachment goes in the folder of its page. Background articles
     have none.
   - Never write a token or a secret in a file.
6. **Tick the wanted line.** If the page answers a line of
   `Background/Wanted articles.md`, change `- [ ]` to `- [x]`. End the line
   with `See [[Background/Page title]].` Do this in the same commit.
7. Run `/finish`. It runs `python3 _tools/check.py` and pushes.

## Project articles

A project article lives under a project page (`Ballad Falls/`,
`Broken Friends/`). It explains one of our systems, why it is so, and what
we tried and dropped. Write it from the code, the pull requests and the
decisions that you read. Cite them by path or number. Link to the
background articles that it needs, and do not repeat them. Mark dates: "As
of November 2026, ...". Do not copy a live doc of a repo (queues, agendas,
decision lists). The Writing guide permits tables, Mermaid and images here.

Write your own summary in the plain style (`/plain-style`), and end with
**Weak spots**.
