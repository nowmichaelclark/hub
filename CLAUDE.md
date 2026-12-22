# For Claude sessions

This repo is Mikey's **hub**. `wiki/` is the Workshop Wiki, a folder of Markdown pages. `_tools/` builds its site. `.claude/dev/` has the shared files that `~/dev` links to. The pages are about his sound and game projects (Ballad Falls, once Driftloom, and Broken Friends) and the background subjects behind them. Mikey does not use the Otterwiki editor, so do not ask him about it. GitHub Pages publishes them at <https://nowmichaelclark.github.io/hub/>. The projects' `research` skills write most of the new pages.

## Start of every session

Read `plan/QUEUE.md`: the phase, the next job and what waits on Mikey. Ideas for later go in `plan/inbox.md`, one line each. Mikey's decisions are in `plan/decisions.md`.

## Rules

- **Keep the Otterwiki layout.** This is only the file and link format that the site builder reads. A page is `wiki/Folder/Page title.md`. The title is the file name, in the same case, and the `# ` heading. Subpages go in a folder with the name of the parent page. Link with `[[Page title]]` or `[[text|Folder/Page title]]`, and match the case.
- **Never invent a source.** If you cannot check a fact against a page that you read, leave it out.
- **One subject on a page.** A page has no word limit. Split it into subpages only when it covers more than one subject. Only `wiki/Wiki/DeepSeek article guide.md` sets word limits, for DeepSeek.
- **Never write a token or a secret in a file.**
- `.claude/settings.json` is the allow list: the commands that run with no prompt. Change it only in a `/workflow` session, with the base list in `.claude/dev/shared/allow-base.json`.
- **Ask before you delete or move a page.** People and DeepSeek read `wiki/Wiki/Writing guide.md` and `wiki/Wiki/DeepSeek article guide.md` on the site. Do not move or copy them.
- **Change `_tools/` only when Mikey asks.** `_tools/build.py` explains how the tools fit together.
- To find a page, list or grep the files. Do not read whole folders. The first paragraph of a page says what it covers.

## Writing style

The pages follow `wiki/Wiki/Writing guide.md`. Your own text (summaries, commits, PR text) is about 80% Simplified Technical English: short sentences, the active voice, simple words. The rules and a scanner are in `/plain-style`.

## Skills (`.claude/skills/`)

The projects' `research` skills write many pages and use these skills. The hub also runs its own sessions, as the projects do (`plan/decisions.md`, H1).

- `/cycle`: read `plan/QUEUE.md` and name the next job. `/cycle start` (or "keep going", "run the wiki") makes this session the conductor: it starts a slew of sessions at once and keeps three running.
- `/write-article`: write a background or project page, with the layout, the size rule and the Wanted articles tick.
- `/verify`: check the facts of a page against its sources, and remove what you cannot check.
- `/finish`: the end of a session (`python3 _tools/check.py`, commit, push).
- `/plain-style`: the style of your own text, and a scanner for `.md` files.
