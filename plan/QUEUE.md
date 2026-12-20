# The queue

Updated: 2026-12-20 (the whole Wanted articles list is written; PRs #83,
#87, #89, #90 and #91 rechecked the sources of the weak pages). Write this file again each time.
Do not add to the end. One line for each job. Ideas for later go in
`plan/inbox.md`. Mikey's decisions are in `plan/decisions.md`.

## Phase

The wiki has 208 pages, and `python3 _tools/check.py` passes. Cloud
threads in the Claude Duet "hub" channel wrote all 128 topics on Wanted
articles between December 13 and 19 (PRs #39 to #82). The list has no
open topic now. PR #83 (December 19) rechecked 25 weak Background pages,
PR #87 (December 20) rechecked the 13 pages that this queue listed, and
PRs #89 to #91 closed most of the smaller gaps that #87 left.
Each thread merges its own PR when the checks pass (Mikey, December 12
and 13).

## Next session (`/cycle`)

- **Nothing is queued.** The "Verify" table lists gaps that the source
  checks could not close, because no reliable page was found. Try one
  again only when a new source appears.
- New articles wait until Mikey names new topics. Do not invent topics
  to fill the list.

## Waits on Mikey

| Job | Needs | Status |
|---|---|---|
| Delete seven stale branches on GitHub (Branches page, trash icon): `work`, `claude/aliasing-d14`, `claude/dynamics-d21`, `claude/g3-rust-changes`, `claude/project-thread-4bod96`, `claude/project-thread-ljd8kf`, `claude/bg-low-level-1`. Their content is on `main`. A cloud session cannot delete a branch. | a minute on GitHub | ready |
| Otterwiki: switch the editor to the setup from PR #29, with the steps in `wiki/Wiki/Otterwiki editor.md`, "Moving from the old setup". The switch deletes the old editor account, so he registers again. | a few minutes on his computer | not known if done |

## Verify (`/verify`)

Gaps that PRs #87 to #91 could not close: no reliable page states the
fact, or the page would not load.

| Page | The gap |
|---|---|
| Background/Data-driven game audio | Valve's Source 2 sound-event files: only community wikis describe them, so the page leaves them out |
| Background/Time, weather and seasons | the Breath of the Wild tempo changes, dawn and dusk bridges and Gerudo Town at night rest on RPGFan and iMore only |
| Background/Godot 4 release history | some 4.4, 4.6 and 4.7 details have no outside report, only Godot's own pages |
| Background/Audio middleware concepts | parameter types, the scatterer, instruments, sends, VCAs, snapshots and banks rest on the FMOD manual only |
| Background/Loudness perception | no AES page states the TD1004 or TD1008 figures; trade reports and ITU-R BS.2434 carry them |
| Background/Plucked strings | reference 1, Carnegie Mellon course notes, would not load; its claims beyond definitions were not rechecked |
| Background/Gyms, sandboxes and debug tools | no studio source gives the metrics of a real level-design gym, and Epic's pages give no default MaxStepHeight |

## Link passes

None open. L5 (See also on the four project pages) was done on
2026-12-20.
