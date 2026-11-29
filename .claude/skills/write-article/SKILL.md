---
name: write-article
description: Use when you write or change a page of the Workshop Wiki, a background article or a project article. Gives the kinds of page, the Otterwiki layout, the size rule, the source rules and the step that ticks Background/Wanted articles.md.
---

# Write an article

The wiki is Markdown in `~/dev/wiki`. Otterwiki edits it and GitHub Pages
publishes it. The projects' `research` skills send you here. Two pages hold
the full rules. Read them by path. Do not copy or move them: people and
DeepSeek read them on the site too.

- `Wiki/Writing guide.md`: the two kinds of article, the style, the file
  and link rules. Read it before every page.
- `Wiki/DeepSeek article guide.md`: the full rules for a background
  article. It is long (about 67 KB). Read the parts that you need (below).

## Steps

1. Choose the kind of page.
   - **Background article**: in `Background/`. It explains a general
     subject for a newcomer, like a good encyclopedia article. It says
     nothing about our code. Every fact has a source that you read.
   - **Project article**: under a project page (`Ballad Falls/`,
     `Broken Friends/`). It explains one of our systems, why it is so, and
     what we tried and dropped. It cites our own code, pull requests and
     decisions by path or number. It links to the background articles that
     it needs and does not repeat them. Do not copy a live doc of the repo
     (queues, agendas, decision lists).
2. Check that the page does not exist. Run `ls` and `grep -ril "<subject>"`
   on the folders. Every page's first paragraph says what it covers. Do not
   read whole folders. If the page exists, change it. Do not make a second
   page.
3. Write one subject on one page, 2,000 words at most. If it is longer,
   split it into subpages (step 5).
4. Write the page.
   - Background: follow the DeepSeek guide, Part 2 (sources), 3 (citations),
     4 (layout), 5 (style) and 8 (Discord Markdown). Parts 1, 9 to 11 are
     for a DeepSeek chat. You can do the work in one session. Each
     fact still needs a page that you read. Keep a quotation of up to 20
     words that holds every name, number and date of the fact. The guide
     sets 600 to 1,800 words for the article (without References) and a
     stub of 150 to 400 words if sources are few. The check in step 6 finds
     the things that Discord cannot show.
   - Project: write from the code, the pull requests and the decisions that
     you read. Name the path, the pull request number or the decision
     number. Mark the date: "As of November 2026, ...".
   - Never invent a source, a link, a number or a quotation. If you cannot
     check a fact against a page that you read, leave it out (`/verify`).
5. Use the Otterwiki layout.
   - The file is `Folder/Page title.md`. The file name is the title, in
     the same case, in sentence case. The first line is `# Page title`.
   - Subpages go in a folder with the name of the parent page, next to it:
     `Ballad Falls.md` and `Ballad Falls/`. A new page for a project goes
     in that project's folder and is linked from the project page.
   - Link with `[[Page title]]` or `[[shown text|Folder/Page title]]`. The
     case must match the file name.
   - Put an attachment (an image) in the folder of its page. Background
     articles have no images, HTML or Mermaid: Discord cannot show them.
   - Never write a token or a secret in a file.
6. Run `/finish`. It runs `python3 _tools/check.py` and pushes.
7. If the article answers a line of `Background/Wanted articles.md`, tick
   it in the same commit. Change `- [ ]` to `- [x]`, and end the line with
   `See [[Background/Page title]].` like the lines that are ticked. If you
   wrote a background article that no line asks for, add no line unless
   Mikey asks.

## Style

The style rules are in `Wiki/Writing guide.md`. They say: American
English, plain words, short paragraphs, the subject in bold in the first
sentence, no Introduction or Summary section, and dates instead of
"recently". The rules
for your own messages (summaries, commits, PR text) are in `/plain-style`.

Write the summary in the plain style, and end with **Weak spots**.
