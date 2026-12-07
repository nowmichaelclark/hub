---
name: write-article
description: Use when you write or change a page of the Workshop Wiki, a background article or a project article. Gives Claude's own way to research and write a page, the standard that the page must meet, the Otterwiki layout and the Wanted articles tick.
---

# Write an article

The wiki is Markdown in `~/dev/hub/wiki`. Otterwiki edits it and GitHub Pages
publishes it. The projects' `research` skills send you here.

This is Claude's method. `wiki/Wiki/DeepSeek article guide.md` is DeepSeek's
method. Its five steps, prompts, fact counts, length limits and code-block
delivery work around a weaker model's limits. Do not follow them. Use the
guide only as a reference for what a finished background article looks
like (the standard below). Do not move or change that guide: DeepSeek uses it.

## What a finished page must be

Every page follows `wiki/Wiki/Writing guide.md`. A background article also meets
`.claude/skills/write-article/standard.md`: sources, references, citations,
layout, style and Discord Markdown, in about 6 KB. It is the reader-facing
part of the DeepSeek guide. Read the 66 KB guide only for a question that
the standard does not answer.

Never invent a source, a link, a number or a quotation. If no page that you
read supports a fact, leave the fact out.

## Steps

1. **Scope.** Read the line in `wiki/Background/Wanted articles.md` or the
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
   a reader needs, and stop. A page has no word limit. Keep a page to one
   subject, and split it into subpages only when it covers more than one.
4. **Check with fresh eyes.** Give the finished page to a subagent that
   did not write it. Tell it to follow `.claude/skills/verify/SKILL.md`:
   open each reference and check each sentence that cites it. Fix what it
   finds. If you cannot use a subagent, run `/verify` yourself.
5. **Lay out the files** (Otterwiki):
   - The file is `Folder/Page title.md` inside `wiki/`, with the title in sentence case
     and the same case in the file name. The first line is `# Page title`.
   - Subpages go in a folder with the name of the parent page, next to it:
     `wiki/Ballad Falls.md` and `wiki/Ballad Falls/`.
   - Link with `[[Page title]]` or `[[shown text|Folder/Page title]]`. The
     case must match the file name. Link the first mention of each
     subject that has a page, and add See also ("Links between pages" in
     the standard).
   - An attachment goes in the folder of its page. Background articles
     have none.
   - Never write a token or a secret in a file.
6. **Tick the wanted line.** If the page answers a line of
   `wiki/Background/Wanted articles.md`, change `- [ ]` to `- [x]`. End the line
   with `See [[Background/Page title]].` Do this in the same commit.
7. Run `/finish`. It runs `python3 _tools/check.py` and pushes.

## Project articles

A project article lives under a project page (`wiki/Ballad Falls/`,
`wiki/Broken Friends/`). It explains one of our systems, why it is so, and what
we tried and dropped. Write it from the code, the pull requests and the
decisions that you read. Cite them by path or number. Link to the
background articles that it needs, and do not repeat them. Mark dates: "As
of November 2026, ...". Do not copy a live doc of a repo (queues, agendas,
decision lists). The Writing guide permits tables, Mermaid and images here.

Write your own summary in the plain style (`/plain-style`), and end with
**Weak spots**.
