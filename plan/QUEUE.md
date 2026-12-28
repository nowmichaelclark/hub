# The queue

Updated: 2026-12-27 (all pages of December 25 and 26 checked against
their sources; procedural generation research of December 27 under way). Write this file again each time.
Do not add to the end. One line for each job. Ideas for later go in
`plan/inbox.md`. Mikey's decisions are in `plan/decisions.md`.

## Phase

The wiki has 443 pages, and `python3 _tools/check.py` passes. Cloud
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
A check the same day (PR #122 and the one after it) took the place of an
agent that starts a row for the game. It added "What to read for each
job", which sorts the Background pages by part of the game, linked it
from the Map and the project's first page, and corrected 13 project
pages against the code of December 25. The game's own build skill sends
its agents only to the Broken Friends folder, so that page is their way
to the Background pages. When a new Background page serves the game, add
it to that list too.
A fifth round (December 26) looked for subjects that the game may need
next. It added B126 to B133 (PR #124): mini-games, repair as play, the
opening minutes of a game, deliveries, wayfinding, curiosity, launching a
character, and dreamlike worlds. It then added B134 to B140: colored
lakes, crystal shapes, geysers, dry lakes, sand dunes, quicksand, and
natural light in dark places. These serve the game's plan for mineral
worlds and its cave and obstacle rows (PR #125). Last came B141 and
B142: small characters in large worlds, and color palettes.
A sixth round went through every line that the game's plans and code mark
as unverified. The project page Unverified lines of the plan answers them
or says who can settle them, and Mineral worlds holds that plan against
sources. It added B143 to B151: changing terrain in play, penitentes,
mineral chimneys, rocks with unusual colors, surfaces of other worlds,
tar seeps, landscape types and their sizes, body size and gait, and
visual styles for small teams. What stays open there needs a run on the
Intel laptop or Mikey's eye, so do not start another round on the same
lines.
On December 27 Mikey asked for research and lab tests on third-person
movement and a rope with a spike. It added B152 to B157, the lab tests M4
to M7 with four Lab pages, and the project page "Approaches to movement",
which waits for Mikey's choice. The writer checked these pages, no fresh
reader yet.
On December 26 and 27 fresh readers checked all pages of these rounds
against their sources (PRs #130 and the one after it). They corrected
72 of the 97 new pages. Most faults were conditions that a sentence had
left out. The project page Findings for the game's sessions (PR #128)
gathers what the wiki's sessions saw in the game's repo, checked at
commit 4dfe215. The other project pages describe the game at aeb43d1 or
earlier. The game's pull requests 82 to 85 came after them, with new
kinds of land and caves that no project page describes yet.
On December 27 Mikey asked for the newest research on procedural
generation. The part on music, sound and motion added B200 to B218: the
math of chords, surprise, rules, structure and rhythm; neural models and
measures of music; sound between sounds, fitted voices, nonlinear strings
and reverb networks; and gaits, timing, follow-through, falling leaves
and learned motion. Three project pages say what each program could use:
New methods for the composer (Ballad Falls), New methods for motion (Bent
Fables) and New methods for movement (Broken Friends). Each ends in tests
for a lab. The Bent Fables pages still describe its app of December 13;
the repo has moved on a lot since then. What is out of date in them, read
on December 28 against commit a07dc0d:
- `Bent Fables`: the look (scenes of real photos that feel natural, D44,
  D45, and any free picture from any site, D38), the music (the app makes
  it now, `music.rs`), the first video (the quiet scenes run now, 119 of
  them), the commands (`library`, `board`, `tidy`, `doctor`, `beat`, `do`,
  `effect`, `cast on` and `inside`), and turning a cast member in the app.
- `How it works`: no word on the camera and `depth`, `fade`, `on` and
  `inside`, ready moves, effects, the beat, the music, the library, the
  board and the scene doctor. Cast mode does record while the scene plays,
  with auto-key on (D27). The sources of pictures (D38) and the count of
  pictures (2,000 lines in the notices, not eight) are old.
- `Georgia fall woods`: the lookbook line of December.
- `New methods for motion` holds, and names its commit.
The part on methods and uses added B180 to B195: an overview, constraint
solving, grammars, sampling, learned levels, quality diversity, programs
that write generators, neural automata, training worlds, world models,
uses, measures of variety, open-ended systems, puzzles, generation in any
order, and learning taste from choices. Because Mikey asked for the
newest work, these pages cite some preprints, always named as preprints
in the text and the reference. The page Expert guide to procedural
generation (folder Hub) is the way in for a session that changes a
generator in any of the programs. Add what the lab finds to it.
The part on worlds and math added B160 to B176: landscape solvers, river
laws, distance bounds, meshing, percolation, topology, even point sets,
aperiodic tiles, wave noise, swirling flow, self-made patterns, trails,
realism measures, plant communities, fitting, and cracks and soft cells.
New methods for the generator (Broken Friends) holds what each gave in a
quick test, and `lab/sketches/worlds/` the programs. Four of its ideas
then went through the lab on the game's own code (E10 to E13, December
28): sealed cave rooms, sponge rooms and dunes, with patches 10 to 12. Later
that day (B160-179 again): the camera in tight caves, dunes that slide
(patch 12 made anew) and sponge rooms with more rock (patch 14). Open: a
sponge with cells of 8 to 12 m, which is what the eye of a bear needs.
On December 28 four more went onto the newer game (d218014, E30 to E35, in
`lab/land/` with patches 20 to 22 of its own): fallen rock at the foot of
walls, the net of ways and a start that is no trap, plants in rings and
bands, and the count of landforms as a check (no). Open: a ramp of loose
ground under the rock (it changes the heights and the rivers), whether the
crust of the plants is too strong (Mikey's eye), and smog kelp, which is
only in the game's plan.
The folder `lab/` and the page Lab (December 27) hold experiments that
Mikey asked for ("do actual lab research and do your own testing on
advanced math"). `lab/README.md` says how to run and add one. Six on
sound and motion wait on Mikey's ears and eye: nine sound files, a clip
and a sheet are in the channel's files, folder proc-gen-listening.
A second round (December 28) has six loops and three long pieces in the
subfolder 2026-12-27-long-pieces, with the answers at the end of "Which is
which.txt". The reverb files need no answer: he settled that on December 6.
One short pack takes the place of all of them: five files, four minutes, in
2026-12-28-short-pack, with what each answer would change in "Which is
which.txt" (`lab/sound/pack.py` makes it). Ask about that one alone.
His answers decide which patches a Ballad Falls session takes: the page
Patches for the music has one for each yes or no (`lab/sound/ready/`), and
Patches for the bear has two for Broken Friends. The sound of a step on six
grounds is ready to hear (`lab/sound/steps.py --files`), but nobody has asked
Mikey if the game wants sound now.
Before a listening test, search `docs/DECISIONS.md` and `docs/BIRDSEYE.md`
of Ballad Falls for an answer that he has given already.
A way back from each place and A shelf of the best seeds came last. The
patch for the first changes the worlds of the seeds, so it lies apart in
`lab/patches/new-worlds/`. It waits on a try with the pad.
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
| Choose how the bear of Broken Friends moves: `wiki/Broken Friends/Approaches to movement.md` recommends way B, one part at a time | a look, and a word in the chat | ready |
| Listen: the tune endings and chords in `proc-gen-listening`, then the six loops and three long pieces in its subfolder 2026-12-27-long-pieces | about 25 minutes, headphones | ready |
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
| Background/Gyms, sandboxes and debug tools | no studio source gives the metrics of a real level-design gym, and Epic's pages give no default MaxStepHeight | Epic's Python API, C++ pages and issue tracker, Game Developer ("Level Design for Combat") |
| Background/Swimming in land mammals | the dog-paddle paper of Fish, DiNenno and Trail (*Anatomical Record*, 2021) did not open, so the page leans on the 2014 meeting abstract and news reports; no source says how a three-legged dog swims | Wiley, a mirror, Purdue veterinary pages, a study of healthy dogs on underwater treadmills (PMC9677400) |
| Background/Opening minutes of a game, Background/Deliveries in games | several developer statements rest on small outlets (Cultured Vultures, Twinfinite) or on posts that developers wrote for Game Developer | GDC Vault summaries, Game Informer, Eurogamer, Edge |
| Background/Sand dunes and ripples | the two slip-face angles (34 and 32 degrees) were read once on City Research Online, which then refused a second reader | the abstract on two university pages, which gives no angles |
| Background/Crystal shapes | 8 of 15 references are sheets of the Handbook of Mineralogy; they feed only the table | Smithsonian, OpenLearn |
| Background/Color palettes for game worlds | what the No Man's Sky, Firewatch and Planet Nomads artists said comes from news reports and a post on Game Developer; Superhot is only an example there | Engadget, GamesBeat, Kill Screen, Thumbsticks |
| Background/Telegraphing hazards | no reliable page describes the shake or cracks before a crumbling platform falls, or stepping stones over water; only wikis and blogs do | Game Developer (also its articles on Rayman Origins and Monochroma), GDC Vault, Kotaku, Yacht Club Games, 80 Level on Tomb Raider |
| Background/Getting up after a fall | the paper "Learning to Get Up" was read as a preprint; the authors' project page now backs its summary, its three stages and the venue (SIGGRAPH 2022) | ACM Digital Library, the authors' project page |
| Background/Difficulty and flow in games | GameFlow (2005) was read in a university copy only. The abstract of Lomas and others (2017) is now backed by Carnegie Mellon's own report on the paper | ACM Digital Library, TU Delft, Carnegie Mellon |
| Background/Playtesting | the miniPXI study was read as a preprint and TRUE as a publisher's abstract; no open copy of either at ACM | ACM Digital Library, Springer Professional, Microsoft Research |
| Background/Motion sickness in games | the console study of Stoffregen and others (2008) was read as an abstract only. A small VR study now compares the two views, but no page gives sickness figures for a third-person camera on an ordinary screen | PubMed, UC Santa Barbara, TheGamer, TechRadar |
| Background/Buoyancy and drag in game physics | no reliable page covers floating ragdolls directly, so that part only names the engine parts (per-bone damping, area overrides) | Godot, Unity, Unreal, CRYENGINE and UNIGINE docs; Game Developer |
| Background/Software Vulkan drivers | no source tests Godot with Vulkan on Xvfb, so the page only says what each part does. Broken Friends itself does it with lavapipe | Mesa docs, the Vulkan guide, the Vulkan loader's own docs, Godot docs |
| Background/Procedural rock formations | the two papers of Paris and others (2019, 2020) were read only as abstracts | HAL (a bot check), the University of Cape Town (its PDF fails), the authors' project pages |
| Background/Horizon maps and sky visibility | Timonen and Westerholm (2010) was read only as an abstract, and the first horizon map paper (Max, 1988) was not found open. Timonen's dissertation is open at doria.fi, but it is student work | Eurographics library, doria.fi |
| Background/Color and transparency | no page states the default format of a mesh's custom channels; it follows from the format number 0 | Godot class reference, source code |
| Background/Changing terrain while a game runs | the Terrain3D part rests on its own class reference and source code; no page gives a measured cost of a collision rebuild | Terrain3D docs and source, Godot source, Unity docs |
| Background/Penitentes, Background/Mineral chimneys | no source shows blades of sulfur or tall blades of salt; the paper on salt grooves and the page of the Dallol study were read in repository copies | Cardiff ORCA, APS Physics, the Wiley page (closed) |
| Background/Rocks with unusual colors | Geology.com, a small outlet, backs some mineral colors; no source names chlorite as the green of banded mudstone | NPS, university pages, papers on red beds |
| Background/Landscape types and their sizes | no open source gives the distance between karst towers at Guilin or between the ranges of the Basin and Range; the end of four long PDFs was not read | a thesis on Guilin, *Geological Quarterly*, USGS PP 500-D |
| Background/Visual styles for small teams | five of ten references are *Game Developer* | PC Gamer, 80 Level, PlayStation.Blog, Game Informer, Valve |
| Background/Terrain erosion | the talus angles and formula (Galin and others, 2019), the stream power figures (Cordonnier and others, 2016) and the timings of Mei and others (2007) were not read by the second reader | Wiley and HAL (a bot check) |
| Background/River channel patterns | Tal and Paola (2007) and Constantine and Dunne (2008) were not read by the second reader | the publisher's pages |
| Background/Grammars and rewriting, Background/Sampling in procedural generation, Background/Quality diversity search | several older papers were read as abstracts only: CGA shape, CGA++, Talton and others, Yeh and others, Duchon and others, CMA-ME, QDAIF, Kulesza and Taskar. Merrell's paper of 2023 did not open | ACM Digital Library, the authors' project pages |
| Background/Machine learning for game levels, Background/Generation in any order | Dream-Cubed and the endless landscapes of December 2026 were read in summaries only | arXiv (rate limited), alphaXiv, the project page |
| Background/Lipschitz bounds for distance fields, Background/Plant communities by program, Background/Self-organized ground patterns, Background/Cracks, fragments and soft cells | read as abstracts or summaries only: Barbier and others (2025), Hart (1996), EcoBrush (2017), and Kessler and Werner (2003). The paper on roads and trails of Llobera and Sluckin stands on a university news page | ACM, Wiley, HAL (a bot check), Science, the University of Cape Town (its PDF fails) |
| Background/Measuring terrain realism | the paper on the realism score does not say how its ten shares were scaled, nor which look-out distance it used | the paper itself; its supplement was not found |
| Background/Generated puzzles | the game progression paper of 2015 was read as an abstract; "Exploring EPCG in The Witness" shows no year | Microsoft Research, the University of Alberta |
| Background/Light shafts and volumetric light, Background/Fog and aerial perspective | Tóth and Umenhoffer (2009) did not open for the second reader; of Bruneton and Neyret (2008) only a part of the abstract | the publisher's pages |
| Background/Feedback delay networks, Background/Timing of natural movement, Background/Falling leaves and paper | Schlecht (2020) was read as a preprint; Flash and Hogan (1985) as an abstract, with the formula from course notes; Field and others (1997) on the ways of falling did not open | aaltodoc and Deep Blue (both refused), PubMed Central |
| Background/Motion matching, Background/Automatic anticipation and follow-through | the GDC talks of Clavet and Bollo have no open text; the cut without a pop rests on Bollo's two pages of 2017 | GDC Vault, SIGGRAPH history archive |
| Background/Optimal transport between sounds, Background/Neural audio models, Background/Physical models with nonlinear parts | no listening test compares transport with a crossfade, and no phone figures exist for the smallest neural synthesizer or the nonlinear string | DAFx 2019 to 2026, arXiv |
| Background/Animating a drawn figure by program | "Generative Cutout Animation" (2026) was read only as an abstract | the Eurographics library, ResearchGate |

## Link passes

None open. L6 was done on 2026-12-25: a See also section on the 40
album cards, the ten mood word pages, the mood pilot, the third
synthesis and the phone-work lab, first-mention links on those pages,
and the third synthesis on the Map. The SIMD line in `plan/inbox.md`
stays open: no Ballad Falls page says whether the core uses SIMD.
