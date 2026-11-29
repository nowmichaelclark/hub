---
name: verify
description: Use to check the facts of a wiki page against the pages that it cites, or against our own code, pull requests and decisions. Removes what you cannot check. Never keeps a fact from memory, and never invents a source.
---

# Verify: check the facts of a page

The wiki has one rule for facts: never invent a source. If you cannot check
a fact against a page that you read, leave it out. A page of the wiki has no
`[unverified]` mark. The pages are read aloud and shared on Discord, so a
fact is in the page and checked, or it is not in the page. This skill checks
a page, and it removes or fixes what fails. You need web access (WebFetch or
WebSearch) for a background article, and the repos for a project article.

The check works best with fresh eyes. If you wrote the page, give the check
to a subagent that did not write it. The rules for which sources are
reliable are in Part 2 of `Wiki/DeepSeek article guide.md`. Use that part
as a reference only. Its audit steps are DeepSeek's method, not yours.

## Steps

1. Take the page that Mikey names, or the pages that you wrote in this
   session. Stop after about 15 sources or claims, so the session stays
   small.
2. **Background article.** For each reference, open its URL (if that
   fails, search for its exact title). Then check each sentence that cites
   it. Wikipedia and other wikis are not sources (Part 2.1).
   - The page states the sentence: keep it.
   - The page states a part of it: keep that part. Look for a reliable page
     for the rest. If you find none, delete the rest.
   - The page gives another figure: correct it everywhere in the page.
   - The page does not state it: look for a reliable page that does, and
     cite that one. If you find none, delete the sentence.
   - You cannot see the page (a login, a paywall, an error): keep the
     sentence and list it as unchecked in **Weak spots**. Do not delete a
     sentence only because you could not see its page.
   - A reference has no URL, or its URL and title cannot be found: it was
     made up. Remove it and treat its sentences as above.
3. **Project article.** Check each claim against the file, the pull request
   or the decision that it names. Open it. Check the number and the path.
   If the code changed since the page was written, say so with a date, or
   correct the page.
4. Check the version and the date. A fact about an old version can be false
   now. Figures that change carry the date of their source.
5. Never mark a fact true from memory. Do not add a source that you did not
   open. Do not type a DOI, an ISBN or a quotation from memory.
6. A claim about speed needs a measurement in the project's repo. If a
   page claims one without it, delete the claim or name the measurement.
7. Run `python3 _tools/check.py`. Then follow `/finish` for the commit.

Write the summary in the plain style (`/plain-style`). Say what you
checked, what you changed and what you could not check. End with **Weak
spots**.
