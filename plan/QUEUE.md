# The queue

Updated: 2026-12-26 (round 4 for Broken Friends: nine Background pages on
engine and code, one project page on faults, six pages extended; before
it, round 3 on engine, design and procedural generation). Write this file again each time.
Do not add to the end. One line for each job. Ideas for later go in
`plan/inbox.md`. Mikey's decisions are in `plan/decisions.md`.

## Phase

The wiki has 325 pages, and `python3 _tools/check.py` passes. Cloud
threads in the Claude Duet "hub" channel wrote all 128 topics on Wanted
articles between December 13 and 19 (PRs #39 to #82). The list has no
open topic now. PR #83 (December 19) rechecked 25 weak Background pages,
PR #87 (December 20) rechecked the 13 pages that this queue listed, and
PRs #89 to #91 closed most of the smaller gaps that #87 left.
On December 25 a thread tried the seven Verify gaps again. The same day,
Mikey asked for more research on what Broken Friends works on now. PR
#114 added B51 to B58 to Wanted articles: terrain erosion, river channel
patterns, waterfalls and caves in nature, depth testing and overdraw,
real-time water rendering, fog and aerial perspective, and light shafts.
A second round the same day added B59 to B64: buoyancy and drag in game
physics, swimming in land mammals, terrain texturing by slope and height,
soil and rock color, procedural plants, and telegraphing hazards. The
follow camera, GPU profiling and scatter placement already had pages.
A third round asked what helps the agents who build Broken Friends. Its
engine and code part added B65 to B74: Jolt Physics in Godot, character
controllers, procedural meshes in Godot, geometry clipmaps, shadow maps,
software Vulkan drivers, comparing rendered images, property-based
testing, Rust compile times, and loading worlds in the background. Its
systems and design part added B101 to B109: difficulty and flow,
failure and respawning, playtesting, climbing, health and injury,
diegetic interfaces, cuteness, teddy bears, and getting up after a fall.
It then added B110 to B113: traversal, boundaries of game worlds,
obstacle courses, and virtual pets, and B123 to B125: motion sickness,
tuning from feedback, and silence in game music.
The world generation part (December 26) read how the game's generator
works and added B85 to B98: procedural caves, rivers and lakes, waterfalls and rock
formations, rock landforms, erosion-like noise, Voronoi diagrams,
gyroids, layered generation, checks of generated worlds, contouring,
mesh cracks, blending of distance fields, and horizon maps. Five project
pages describe the code: how a zone is made, rivers and falls, cave
shapes, rock forms, and the families of faults.
A fourth round (December 26) went through the game's fixes for places
where its agents guessed or had to repeat work. It added B114 to B122:
measuring small speed changes, fast processor code in Rust, unloading
native libraries, native crashes, parallel work in Git, mipmaps and
texture seams, height queries on terrain, hysteresis, and springs. The
project page "Faults in the running game" lists the faults themselves.
Each thread merges its own PR when the checks pass (Mikey, December 12
and 13).

## Next session (`/cycle`)

- **Nothing is queued.** The "Verify" table lists gaps that the source
  checks could not close, because no reliable page was found. Try one
  again only when a new source appears.
- New articles wait until Mikey names new topics. Do not invent topics
  to fill the list. When Mikey asks for research on a project's current
  work, take the topics from that project's queue rows, as on December 25.

## Waits on Mikey

| Job | Needs | Status |
|---|---|---|
| Delete seven stale branches on GitHub (Branches page, trash icon): `work`, `claude/aliasing-d14`, `claude/dynamics-d21`, `claude/g3-rust-changes`, `claude/project-thread-4bod96`, `claude/project-thread-ljd8kf`, `claude/bg-low-level-1`. Their content is on `main`. A cloud session cannot delete a branch. | a minute on GitHub | ready |

## Verify (`/verify`)

Gaps that stay open after the retry of December 25. "Looked" says where
that retry searched, so the next try can start somewhere new.

| Page | The gap | Looked |
|---|---|---|
| Background/Data-driven game audio | Valve's Source 2 sound-event files: only community wikis describe them, so the page leaves them out | Valve Developer Community (a wiki), PC Gamer and GameSpot on the Alyx workshop tools, A Sound Effect |
| Background/Time, weather and seasons | the dawn and dusk bridges rest on iMore only, and Gerudo Town at night on RPGFan only. *Famitsu* (April 21, 2017) now backs the slow change of tempo and instruments in the villages | Famitsu interviews of April 20 and 21, 2017; Nintendo Everything; Game Watch |
| Background/Godot 4 release history | 4.4 (UID files, runtime WAV loading, the renderer fallback, 2D batching), most 4.6 Android details and the 4.7 Java interfaces still have only Godot's own pages. PocketGamer.biz now backs the 4.6 Jolt default for new projects | devclass, heise, GamingOnLinux, 80 Level, Linuxiac, PocketGamer.biz |
| Background/Audio middleware concepts | the scatterer, instruments, sends, VCAs, snapshot types and banks rest on the FMOD manual only. A Sound Effect now backs the parameter types | PocketGamer.biz (FMOD Studio 2.0), 80 Level, A Sound Effect |
| Background/Loudness perception | TD1004's own figures still come from Radio World and ITU-R BS.2434; AES has no public TD1004 page. TD1008 is now closed with AES's own document | aes.org technical documents and loudness pages |
| Background/Plucked strings | reference 1 (Carnegie Mellon) loads again and states every claim. The tuning error, decay by pitch and fixed cost rest on it alone, and course notes may carry only definitions | CCRMA (Smith), Sound On Sound "Synth Secrets", Kevin Karplus's own page |
| Background/Gyms, sandboxes and debug tools | no studio source gives the metrics of a real level-design gym, and Epic's pages give no default MaxStepHeight | Epic's Python API and issue tracker, Game Developer ("Level Design for Combat") |
| Background/Swimming in land mammals | the dog-paddle paper of Fish, DiNenno and Trail (*Anatomical Record*, 2021) did not open, so the page leans on the 2014 meeting abstract and news reports; no source says how a three-legged dog swims | Wiley, a mirror, Purdue veterinary pages |
| Background/Procedural plants | the Weber and Penn paper (1995) could not be read at ACM, so it supports only its abstract; its levels, radius rule and distance figures are left out | ACM Digital Library, the SIGGRAPH History Archives |
| Background/Telegraphing hazards | no reliable page describes the shake or cracks before a crumbling platform falls, or stepping stones over water; only wikis and blogs do | Game Developer, GDC Vault, Kotaku, Yacht Club Games |
| Background/Getting up after a fall | the paper "Learning to Get Up" (ACM, 2022) opened for the writer as a preprint only, so the claims about simulated characters are not checked at the publisher | ACM Digital Library |
| Background/Difficulty and flow in games | GameFlow (2005) and Lomas and others (2017) refused the checker at ACM; the writer read the first in a university copy and the abstract of the second at TU Delft | ACM Digital Library |
| Background/Playtesting | the miniPXI and TRUE papers refused the checker at ACM; the writer read a preprint and a publisher's abstract | ACM Digital Library, Springer Professional |
| Background/Motion sickness in games | the console study of Stoffregen and others (2008) was read as an abstract only, and no reliable page measures sickness from a third-person camera on an ordinary screen | PubMed, TheGamer, TechRadar |
| Background/Buoyancy and drag in game physics | no reliable page covers floating ragdolls directly, so that part only names the engine parts (per-bone damping, area overrides) | Godot, Unity and Unreal docs; Game Developer |
| Background/Software Vulkan drivers | no source tests Godot with Vulkan on Xvfb, so the page only says what each part does. The Vulkan loader's own `LoaderDriverInterface.md` did not load | GitHub (rate limit), Mesa docs, the Vulkan guide |
| Background/Comparing rendered images | the Chrome guide to Skia Gold is an older copy, and the SSIM and compiler-testing papers were read as abstracts only | Chromium source pages, IEEE, Imperial College London |
| Background/Procedural rock formations | the two papers of Paris and others (2019, 2020) were read only as abstracts, because HAL turned the reader away and the Cape Town copy did not load | HAL, the authors' project pages |
| Background/Procedural rivers and lakes | the paper of 2013 does not state the unit of the drainage area in its discharge formula clearly | Purdue's copy of the paper |
| Background/Procedural waterfalls | the break-up formula of Horeni comes through a conference paper of 2015 that gives no unit for the length; meters are assumed | IAHR paper, U.S. Bureau of Reclamation |
| Background/Horizon maps and sky visibility | Timonen and Westerholm (2010) was read only as an abstract, and the first horizon map paper (Max, 1988) was not found open | Eurographics library |
| Background/Measuring small speed changes | the papers of Mytkowicz and of Kalibera were read as abstracts only | the authors' pages at the University of Lugano |
| Background/Native crashes | the paper on tests that fail rarely (Shaker) shows no year or venue on its PDF; its figures come from a summary | the PDF itself |
| Background/Color and transparency | no page states the default format of a mesh's custom channels; it follows from the format number 0 | Godot class reference, source code |
| Background/Springs and smoothing | the common spring solution without a step limit rests on personal blogs only, so the page leaves it out | Game Developer, Unity, Box2D |

## Link passes

None open. L6 was done on 2026-12-25: a See also section on the 40
album cards, the ten mood word pages, the mood pilot, the third
synthesis and the phone-work lab, first-mention links on those pages,
and the third synthesis on the Map. The SIMD line in `plan/inbox.md`
stays open: no Ballad Falls page says whether the core uses SIMD.
