# The briefs of the wiki's run

The conductor fills in the parts in angle brackets. A session that
waits gets this line first:

"WAIT FIRST: reply "Waiting for the conductor's go." and end your turn.
Do nothing else. On "go", run `git fetch origin && git checkout -B
claude/<job> origin/main`, then begin."

Name the branch after the job (`claude/d19-reverb`), never a shared name
such as `work`: a stale shared branch on origin makes the next sessions'
start-up checks warn (the run of 2026-12-06). Push the branch only to
open a pull request. A cloud session cannot delete a branch on origin
(the proxy refuses it, 2026-12-07), so a branch pushed without a PR stays
until Mikey deletes it on GitHub. A PR's branch goes away when it
merges.

Every brief then starts with this line:

"You are one session of a hub run. The conductor (another session)
started it for Mikey. Work in nowmichaelclark/hub and follow its
CLAUDE.md."

Every brief ends with this paragraph:

"Finish with /finish. Push to main as it says. If your session may not
push to main, push your branch, open a pull request, and merge it
yourself once check.py passes: a page change needs no review. Pull and
rebase first. If another session changed the same file, keep both
changes. Do not push your branch to origin unless you open a PR. Send the
conductor a short note with send_message (session "@parent"): the page
path, the commit on main, the main sources, the links you added, and
Weak spots. End with the same summary."

## An article

"Task: write Wanted article <number>, "<title>", with /write-article
(its line is in wiki/Background/Wanted articles.md). Research it
properly and never invent a source. <One sentence on why it matters to
a project now, if it does.>

Link the first mention of any subject that has a wiki page, and add a
See also section, as the write-article standard says. Edit no other page
except your line in Wanted articles (tick it). The link pass adds links
back to your page and keeps wiki/Map.md."

## A link pass

"Task: the link pass. Read the pages that changed since the last link
pass (`git log` on wiki/), and the pages they relate to.

1. Add the links that a reader would want, by the write-article
   standard: first mentions and See also between background articles,
   project pages to the background articles they use, and project pages
   to each other. Background articles do not link to project pages.
   Change no other words.
2. Add each new page to wiki/Map.md, in its group, with a one-line
   description. Update the line that says how its group connects to the
   others."

## A tools job

"Task: <the job in plan/QUEUE.md>. This changes _tools/, so open a pull
request and do not merge it: Mikey reviews it. Read _tools/build.py
first, which explains how the tools fit together. Keep the site fast on
cheap, old phones: no new dependency and no large script."
