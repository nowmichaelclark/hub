# The queue

Updated: 2026-12-06 (the first wiki run: 16 sessions, 3 at a time). Write
this file again each time. Do not add to the end. One line for each job.
Ideas for later go in `plan/inbox.md`. Mikey's decisions are in
`plan/decisions.md`.

## Phase

The wiki has 55 pages. `wiki/Background/Wanted articles.md` has 121 open
topics. Background articles did not link to each other until now. Mikey
wants the wiki linked like Wikipedia, with a map (H1 to H3).

## Next session (`/cycle`)

- **The run of 2026-12-06** works down the tables below, three at a time.
  A link pass follows every three articles. The tools job runs beside no
  link pass.
- After the run: a `/cycle start` takes the next open lines of Wanted
  articles from the top, after the "Next" table.

## Waits on Mikey

| Job | Needs | Status |
|---|---|---|
| PR #20, the hub's `/cycle start` and the link rules | your review | ready |
| The idea map (tools job) | your review of its PR | after the job runs |

## Articles (`/write-article`)

The order puts first what serves live project work, then the subjects
that changed after Claude's training.

| # | Article | Why now | Status |
|---|---|---|---|
| D15 | FM synthesis | Ballad Falls' FM attack (item 128) | running |
| D46 | Listening tests | Mikey heard no difference twice in the mix items | running |
| D19 | Reverb and delay | Ballad Falls' mid reverb (item 129) | waits |
| D43 | Loudness perception | the LUFS and LU checks | waits |
| G9 | SIMD on ARM and WebAssembly | SIMD in Ballad Falls' inbox | waits |
| G2 | Android changes for game developers | F-Droid in February 2027 | waits |
| D16 | Plucked strings | the kalimba | waits |
| D34 | Ambient music and kankyo ongaku | the feel of Ballad Falls | waits |
| G3 | Rust changes for games and WebAssembly | both projects' Rust | waits |
| D21 | Dynamics | the master's compressor and limiter | waits |
| D14 | Aliasing | real-time synthesis on phones | waits |

### Next, not started

| # | Article | Why |
|---|---|---|
| G17 | Shader compilation stutter | Broken Friends |
| B48 | Art without imported files in 3D | Broken Friends |
| D13 | Subtractive synthesis | Ballad Falls' voices |

## Link passes

| # | Job | Status |
|---|---|---|
| L1 | Links between the existing pages, and `wiki/Map.md` | running |
| L2 | Links back to D15, D46, D19 | waits |
| L3 | Links back to D43, G9, G2, D16, D34 | waits |
| L4 | Links back to G3, D21, D14 | waits |

## Tools (a PR that Mikey reviews)

| # | Job | Status |
|---|---|---|
| T1 | The idea map: a graph of the links on the site, and "What links here" on each page | waits (after L2) |
