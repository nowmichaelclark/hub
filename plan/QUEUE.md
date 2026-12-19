# The queue

Updated: 2026-12-20 (the whole Wanted articles list is written; PR #83
rechecked the sources of 25 weak pages). Write this file again each time.
Do not add to the end. One line for each job. Ideas for later go in
`plan/inbox.md`. Mikey's decisions are in `plan/decisions.md`.

## Phase

The wiki has 207 pages, and `python3 _tools/check.py` passes. Cloud
threads in the Claude Duet "hub" channel wrote all 128 topics on Wanted
articles between December 13 and 19 (PRs #39 to #82). The list has no
open topic now. PR #83 (December 19) rechecked 25 weak Background pages.
The work now is to make the thin pages stronger, not to add new ones.
Each thread merges its own PR when the checks pass (Mikey, December 12
and 13).

## Next session (`/cycle`)

- **Next: the "Verify" table below.** Each row is one `/verify` session.
  Up to three can run at once.
- New articles wait until Mikey names new topics. Do not invent topics
  to fill the list.

## Waits on Mikey

| Job | Needs | Status |
|---|---|---|
| Delete seven stale branches on GitHub (Branches page, trash icon): `work`, `claude/aliasing-d14`, `claude/dynamics-d21`, `claude/g3-rust-changes`, `claude/project-thread-4bod96`, `claude/project-thread-ljd8kf`, `claude/bg-low-level-1`. Their content is on `main`. A cloud session cannot delete a branch. | a minute on GitHub | ready |
| Otterwiki: switch the editor to the setup from PR #29, with the steps in `wiki/Wiki/Otterwiki editor.md`, "Moving from the old setup". The switch deletes the old editor account, so he registers again. | a few minutes on his computer | not known if done |

## Verify (`/verify`)

| Page | The gap |
|---|---|
| Background/Listening tests | the original ABX sources; the table is its own calculation (not checked since Dec 6) |
| Background/Aliasing | a third of the facts rest on one paper (JASA 2012) (not checked since Dec 6) |
| Background/Loudness perception | ISO 226, ISO 532, AES TD1004 and ATSC A/85 not read (not checked since Dec 6) |
| Background/Plucked strings | no source on the harp; a third of the citations from CCRMA (not checked since Dec 6) |
| Background/SIMD on ARM and WebAssembly | thin Arm Neon sources (not checked since Dec 6) |
| Background/Audio middleware concepts | five FMOD manual pages would not load, so the FMOD facts are unchecked |
| Background/Data-driven game audio | most Valve facts cite the Valve Developer Community, a wiki |
| Background/Wet fur, dirt and tears | Godot's docs carry about half of the citations |
| Background/Time, weather and seasons | the Breath of the Wild day and night music rests on one review (RPGFan) |
| Background/Adaptive music | the Wwise claims rest on Audiokinetic's blog and tutorials, not the Wwise Help |
| Background/Godot 4 release history | Godot's own site still carries more than half of the facts |
| Background/Time and offline progress | says little about time zones |
| Background/Gyms, sandboxes and debug tools | says little about step heights |

## Link passes

| # | Job | Status |
|---|---|---|
| L5 | `Ballad Falls.md` and `Broken Friends.md` get See also sections (`Bent Fables.md` and `Hub.md` have them) | ready |
