---
name: finish
description: Use at the end of every wiki session, before the final summary. Runs the check, fixes what it reports in the pages you touched, commits with a message that says what changed, pushes to main and ends with Weak spots.
---

# Finish: the end of a wiki session

1. Run `python3 _tools/check.py`. It needs no packages. It reports broken
   links (the case must match) and pages with no title. It also reports
   background articles that Discord cannot carry, pages over 3,000 words
   and faults in `.claude/skills/`.
2. Fix what it reports in the pages that you touched. Mention a problem in
   a page that you did not touch in the summary. Do not fix it.
3. If you wrote an article from `Background/Wanted articles.md`, check that
   its line is ticked (`/write-article`).
4. Make one commit for each piece of work. The message says what changed:
   `<Area>: <what changed>`, for example `Broken Friends: the water
   rendering article`. Do not change git config.
5. Push to `main`: `git pull --rebase origin main`, then `git push origin
   HEAD:main`. If a session of a project pushed at the same time, keep both
   changes. GitHub then builds the site and the audio by itself. A change
   to a page needs no other step.
6. A change to `_tools/`, `.github/` or `.claude/` is not a page change.
   Open a pull request for it. Do not push it to `main`, and do not merge
   it. Mikey reviews it.
7. At the end of your summary, write **Weak spots**: the real problems that
   you found, or "none". Do not write a fixed number. A count makes a
   session find problems that are not there.

Write the summary in the plain style (`/plain-style`).
