# Bent Fables

**Bent Fables** makes short black and white [[cutout animations|Background/Cutout animation]] for YouTube, in the look of paper cutouts that turn on pins. Mikey started it on December 7, 2026. As of December 13, 2026, it is a Rust app, `bent`, made only for cutout animation: Mikey uses it with the mouse, and Claude uses it through the same files and commands. Later, the Broken Friends cutscenes use the same rig and scene files.

- Code, plans and assets: <https://github.com/nowmichaelclark/bentfables>

## The look

The look is the early Monty Python animations, such as "Sit Up" in series 1, episode 1: black and white paper cutouts on pins (decision D4). Splashes of color may come later. The pictures are real photos and old prints, never AI-made pictures (D6), and every part of a video must be safe for commercial use, because Mikey may sell the work later (D1). Each video has its own feel (D8). The YouTube videos are 4:3 at 4K and 30 frames a second (D9).

The music will come from the [[Ballad Falls]] core, so every sound is made by Mikey's own code (D2). The first videos have no music, and Mikey adds music himself when he uploads them (D7).

## The app

`bent` alone opens the app (D15). Its window has a 4:3 stage, a joint view beside it, and a timeline under both. Its menus are Scene, Cast, Cut out, Background, Play, Mode, Puppet and Help, and Help lists the keys and the mouse.

- **Three modes.** Play only watches the scene. Puppet moves the joints. Cast adds, moves, scales, stacks and removes the puppets of a scene. Removing a puppet (Delete) takes all its keys with it, and Z puts both back.
- **Cut out** makes a new puppet from a photo: the source and the license, the mask, Mikey's brush fixes to the mask, the parts, the pins and the first joint limits.
- **Background** makes a background from a photo: a crop, made grey, with a lighter, softer copy.
- **Fill in from Commons.** In the source forms of Cut out and Background, Mikey can paste the link of a Wikimedia Commons file. The app fills in the page, the author, the title and the license, and downloads the largest copy of the picture. It fills in no license that needs his yes first, such as CC BY-SA.
- **The timeline** shows every puppet and all its keys, the full width of the window (D20). Mikey can open one joint alone and show only its turns, its squashes and stretches, or its moves. He can pick keys, move them to another drawing, delete them, copy and paste them, and change their ease.
- **Auto-key** is a mode that Mikey turns on and off (D22). On, each pose that he sets becomes a key. Off, he can move and turn parts freely, also while the scene plays, and nothing goes into the keys.
- **Keys while playing.** With auto-key on, a drag while the scene plays records a take of the picked channel.
- **The joint view** shows the picked part up close (D19), and Mikey can pose the joints in it too (D23).
- **Claude's copy.** When Claude changes a scene that Mikey has open, Claude writes a separate copy, and a bar in the app lets Mikey switch between his version and Claude's (D21).

The parts of the app, and how a scene becomes a video, are in [[How it works|Bent Fables/How it works]].

## Claude's commands

Claude works through the same files with commands of `bent`:

- `bent scene` reads a scene, checks it, and adds, moves or deletes keys and cast members, so that Claude does not write the JSON by hand. It can also set a whole pose in one command, turn a whole cast member, and remove a cast member with its keys, as Delete does in the app.
- `bent cut` cuts a puppet out of a photo, from the mask to the rig.
- `bent backdrop` makes a background.
- `bent commons` reads a Wikimedia Commons file page and downloads the picture, as Fill in from Commons does in the app.
- `bent <scene>` renders the video, and `--sheet` writes a small picture of 12 frames for Claude to look at.

The commands are in `plan/claude-tools.md` and `plan/format.md` in the repo.

## The first video

The first video is gentle and looks somewhat natural: a skunk lies among fallen leaves, opens its mouth, and moves its paws, legs or belly a little (D8). The skunk is cut from an 1874 color lithograph by L. Prang & Co. The place is the [[Georgia fall woods|Bent Fables/Georgia fall woods]], and the video draws 30 pictures a second (D11). As of December 13, 2026, the newest version still waits for Mikey to watch it (row B-007). A second puppet, a Kurdish man smoking a pipe, is cut from a public domain painting by Max Karl Tilke. The man now uses the larger original of the painting on Wikimedia Commons, 538 by 881 pixels (row B-029). On December 12, Mikey's two scenes that he made before that move were fitted to the larger picture.

## Where to read more

The repo holds the live state: the agenda in `plan/QUEUE.md`, Mikey's decisions in `plan/decisions.md`, the file formats in `plan/format.md` and the setup in `plan/tech.md`. Each outside picture is listed with its license in `THIRD-PARTY-NOTICES.md`. The repo's `lookbook/` folder has a short reference page for each place that a video shows. The research behind each place is here.

## Pages

- [[How it works|Bent Fables/How it works]]: cutting a puppet from a photo, the rig and its joints, keys and easing, the cast, rendering, and the tests.
- [[New methods for motion|Bent Fables/New methods for motion]]: leaves that flutter, the beat at the end of a movement, and other ideas from research, with a verdict for each.
- [[Expert guide to procedural generation|Hub/Expert guide to procedural generation]]: how to pick a method for anything that a seed or a program makes, and how to judge it.
- [[Georgia fall woods|Bent Fables/Georgia fall woods]]: the trees, leaves, ground and light of the north Georgia mountains near a waterfall in the fall.

## See also

- [[Background removal|Background/Background removal]]: how a figure is cut out of a photo, and the light fringe at its edge.
- [[Picture licenses|Background/Picture licenses]]: the public domain, Creative Commons, and the Pexels and Unsplash licenses.
- [[Animating on twos|Background/Animating on twos]]: drawn frame rates against video frame rates, and grain that holds still or boils.
