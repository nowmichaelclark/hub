# The queue

Updated: 2026-12-20 (the whole Wanted articles list is written; PRs #83
and #86 rechecked the sources of 38 weak pages). Write this file again each time.
Do not add to the end. One line for each job. Ideas for later go in
`plan/inbox.md`. Mikey's decisions are in `plan/decisions.md`.

## Phase

The wiki has 207 pages, and `python3 _tools/check.py` passes. Cloud
threads in the Claude Duet "hub" channel wrote all 128 topics on Wanted
articles between December 13 and 19 (PRs #39 to #82). The list has no
open topic now. PR #83 (December 19) rechecked 25 weak Background pages,
and PR #86 (December 20) rechecked the 13 pages that this queue listed.
The work now is to make the thin pages stronger, not to add new ones.
Each thread merges its own PR when the checks pass (Mikey, December 12
and 13).

## Next session (`/cycle`)

- **Next: link pass L5** (below). Then the smaller gaps in the "Verify"
  table, one `/verify` session for each row, up to three at once.
- New articles wait until Mikey names new topics. Do not invent topics
  to fill the list.

## Waits on Mikey

| Job | Needs | Status |
|---|---|---|
| Delete seven stale branches on GitHub (Branches page, trash icon): `work`, `claude/aliasing-d14`, `claude/dynamics-d21`, `claude/g3-rust-changes`, `claude/project-thread-4bod96`, `claude/project-thread-ljd8kf`, `claude/bg-low-level-1`. Their content is on `main`. A cloud session cannot delete a branch. | a minute on GitHub | ready |
| Otterwiki: switch the editor to the setup from PR #29, with the steps in `wiki/Wiki/Otterwiki editor.md`, "Moving from the old setup". The switch deletes the old editor account, so he registers again. | a few minutes on his computer | not known if done |

## Verify (`/verify`)

The gaps that the source checks of PR #86 could not close.

| Page | The gap |
|---|---|
| Background/Data-driven game audio | Valve's sound-event file details were removed, because only the Valve Developer Community (a wiki) states them; the Max and Pd part leans on Puckette's own site and was not rechecked |
| Background/Adaptive music | the Wwise Help (audiokinetic.com/library) would not load, so the Wwise claims rest on Audiokinetic's tutorials and two outlets |
| Background/Time, weather and seasons | no Nintendo or developer source for the Breath of the Wild day and night music; RPGFan and iMore only |
| Background/Godot 4 release history | Godot's own pages still carry about 63% of the sentences, mostly API changes |
| Background/Audio middleware concepts | the FMOD manual carries about a third of the citations; the Musitechnic reference was not rechecked |
| Background/Loudness perception | AES TD1004 figures come only from ITU-R BS.2434; the EBU and BS.1770 sources were not re-read |
| Background/Plucked strings | the CMU page "12.2 Commuted synthesis" would not load, so its facts were not rechecked |
| Background/Gyms, sandboxes and debug tools | no talk or outlet gives step heights used in real level-design gyms |

## Link passes

| # | Job | Status |
|---|---|---|
| L5 | `Ballad Falls.md` and `Broken Friends.md` get See also sections (`Bent Fables.md` and `Hub.md` have them) | ready |
