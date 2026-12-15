# Cutout cutscenes

**Cutout cutscenes** are the planned story scenes of Broken Friends: short animations of black and white paper cutouts that turn on pins, in the style of the early Monty Python animations. Mikey decided that this animation work lives in its own repo, Bent Fables, that YouTube videos come first, and that Broken Friends cutscenes come later from the same files (decision D3 of Bent Fables). As of December 2026, Bent Fables renders videos, and the game has no cutscene player yet.

## The look

Mikey chose black and white paper cutouts on pins, like "Sit Up" in the first episode of Monty Python's Flying Circus, with splashes of color perhaps later (decision D4). [[Cutout animation|Background/Cutout animation]] covers the form in general. Music for the scenes comes from the Ballad Falls core, and in the game the music will change with the place (decision D2).

## One set of files for both

Bent Fables describes each figure and each scene in two small JSON files, and its format notes say that the Broken Friends player will read both, so they must stay small and plain (`plan/format.md`):

- **The rig file** is one figure: a tree of parts, each a picture or a plain paper shape, that turn on pins. A part can hang on a parent, sit in a draw order, belong to a swap group such as an open and a closed jaw, and have limits on how far its joint turns.
- **The scene file** places figures on a 4:3 stage and moves their parts with timed keys that turn, move, show or hide a part, with easing between keys. The drawings can update at 30, 15 or 10 a second inside a 30 frames per second video, for the stepped motion of hand-moved paper.

A reader must refuse a file whose format it does not know, and unknown fields are errors, so a typing mistake does not pass in silence. Rendering is deterministic: the only random state is the scene's seed. [[How it works|Bent Fables/How it works]] explains the rig, the scene, poses, paper grain and rendering in full.

## The player in the game

The Bent Fables notes give two reasons why the videos do not use Godot now: Godot's Movie Maker needs a window and the graphics card, while a renderer that runs on the processor works in the background and lets Claude check frames without Mikey's screen. They plan a small player for Broken Friends later instead (`plan/tech.md` of Bent Fables). Two ideas for it wait in the Bent Fables inbox:

- **A small Rust node** in the game that reads the same rig and scene files.
- **Cutouts made from the game's own 3D models**, drawn in black and white, so the cutscene characters match the game.

Neither is built or decided as of December 2026, and the Broken Friends repo has no cutscene code or plan yet.

## Sources

The Bent Fables repo `nowmichaelclark/bentfables`: decisions D2, D3 and D4 in `plan/decisions.md`; `plan/format.md`; `plan/tech.md`; and `plan/inbox.md`. The Broken Friends repo `nowmichaelclark/brokenfriends`, searched for cutscene code and plans in December 2026.

## See also

- [[Bent Fables]]
- [[How it works|Bent Fables/How it works]]
- [[Cutout animation|Background/Cutout animation]]
- [[The bear|Broken Friends/The bear]]
