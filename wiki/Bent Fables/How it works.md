# How it works

**How Bent Fables works** is the path from a photo to a video: a photo becomes a puppet of paper parts on pins, a scene puts puppets on a stage and gives them keys, and the renderer draws the frames and writes an MP4. This page follows that path as it stands on December 13, 2026. The app that Mikey uses for each step is on the [[Bent Fables]] page. The file formats are in `plan/format.md` in the repo.

## A puppet from a photo

`bent cut` cuts one picture into paper parts and writes a rig (`src/cut/mod.rs`). The app's Cut out menu runs the same commands that Claude runs.

1. **New.** `bent cut new` makes the figure's folder, `assets/<figure>/`. It writes `cut.json` with the source of the picture: its path and page, the author, the license, a check that it is not AI-made, and a sha256 hash. It also adds a row to `THIRD-PARTY-NOTICES.md`.
2. **Mask.** `bent cut mask` runs BiRefNet-lite, a [[background removal|Background/Background removal]] model, to find the figure. It writes `mask.png` at the size of the photo.
3. **Brush.** Mikey fixes the mask with a round brush. The strokes are kept in `brush.json`, apart from the mask, so a new model run keeps them, and the same files always make the same parts. The brush only says which pixels are figure (D6).
4. **Parts.** Each moving part is a polygon in picture pixels, with a parent and a pin. One part can be "the rest of the figure", so Mikey draws only the parts that move. `bent cut parts` cuts each part with a crisp paper edge, makes it black and white, and writes `parts/*.png` and the rig file.
5. **Limits.** `bent cut limits` gives each joint a first range of motion (see below).
6. **Sheet.** `bent cut sheet` puts the parts back together in one small picture, with the pins marked, so that Claude can check the cut without loading the full photo.

### Sources from Wikimedia Commons

For a picture on Wikimedia Commons, `bent commons <link>` fills in the source (`src/commons.rs`, bentfables pull request #4). The source forms of Cut out and Background run the same command with their "Fill in from Commons" button (`src/app/commons.rs`).

1. **One question to Commons.** The command asks the Commons API once for the file page, its categories and its original file. From the answer it takes the page, the author, the title and the license. The original file is the largest copy of the picture.
2. **The license rules.** The public domain, CC0 and CC BY 2.0, 3.0 and 4.0 fill in the license. CC BY-SA and any license not on the list fill in none, and a note says why: a CC BY-SA picture needs Mikey's yes first. For an NC or ND license the command downloads nothing.
3. **No AI-made pictures.** A file in an AI-generated category on Commons is refused (D6). The "not AI-made" box is cleared for each new picture, because Mikey checks each one himself.
4. **The download.** The original goes to `~/.cache/bentfables/sources/`, only for a JPEG or PNG file of 200 MB or less. The form then opens it in place of the photo that Mikey picked, and a name that he typed stays.

The command uses `curl`, so `bent` needs no TLS library of its own (`plan/tech.md`, "Fill in from Commons"). The cloud session that wrote it could not reach Commons, so as of December 13, 2026, the field names come from the API documentation, and no live download has been tried. The tests use saved answers for each kind of license.

The first cutting tool was a Python script, `tools/cut.py`. Decision D10 moved the tools to Rust where a good Rust option exists, and row B-012 wrote `bent cut` to make the same files. `src/cut/pil.rs` copies the resize, blur, max filter and polygon fill of the Pillow image library, and the `mozjpeg` crate decodes JPEG as Pillow does. On December 8, 2026, the Rust tool gave the same rig files, byte for byte, and the same part pixels as the Python tool for the skunk and five leaves. Mikey then agreed to delete the Python tool (D14).

### The model on a small laptop

The model runs in ONNX Runtime, loaded by the `ort` crate, on the processor (`plan/tech.md`, "The cut"). The published BiRefNet-lite file takes a 1,024 pixel picture, and on Mikey's laptop it needed 3.3 to 3.5 GB of memory. The graphics card, with 4 GB, ran out of memory or gave broken results. So `tools/export_birefnet.py`, a one-time PyTorch script, exports the model again for a 512 pixel picture. On the skunk, that needs about 1.2 GB and under 10 seconds. The two masks of the skunk mostly agree: the 512 pixel mask kept the pale tip of the tail, and the 1,024 pixel mask kept a few more thin hairs. Mikey chose BiRefNet because its license is MIT, while BRIA's RMBG-2.0 is for non-commercial use only (D1).

### Pads, grey and the white fringe

A part grows past its cut line by a pad, so no gap shows when it turns on its pin. A part also turns into grey: the brightness of each pixel, stretched so that two percentiles of the figure's own pixels become black and white.

The model's mask is soft at fine hair and fur. The hard paper cut keeps the photo's background between the hairs, and after the black and white stretch a light background turns almost white. On the skunk it showed as a white rim on a dark scene. Row B-015 added the fringe step (`src/cut/fringe.rs`). In a band at the edge, it finds the background color from the pixels just outside the mask. A pixel near that color becomes clear, a dark hair stays, and the color of a half-clear pixel is unmixed from the background. The band is 0.52% of the picture's long side, and both numbers were tuned on the skunk only. Mikey called the result good enough for now, though some white still shows on the finest hairs (D17).

### Paper patches

A part cut out of the middle of another part, such as an arm over the chest, leaves a hole in the part under it. `bent cut parts` fills the hole with one flat grey, the median of the pixels in a 3 pixel ring around the hole (D18, row B-026). Mikey can pick another grey, or keep the hole open. A patch has no detail and no AI fill.

### A bigger copy

A figure can move to a bigger copy of the same photo (row B-029). `bent cut bigger` checks that the new copy matches the old one when made small. It then scales the mask, the brush strokes, the outlines and the pins, cuts the parts again, and fits each scene that uses the figure, so the scenes look the same. The model does not run again. A scene that the move did not reach can be fitted later with `bent cut fit <figure> <scene> --was <width>x<height>` (`src/cut/bigger.rs`). The Kurdish man moved from a 500 by 819 pixel copy to the 538 by 881 pixel original on Commons. On December 12, 2026, `bent cut fit` fitted two scenes that Mikey made before that move. The man's scale went down, and the move keys of his parts went up by the same factor, so he looks as he did.

## The rig

A rig (`<figure>.rig.json`) is one figure: a tree of parts that turn on pins. Each part has a picture or a plain paper shape, a parent, a pin in its own picture, and the place of that pin in its parent's picture. A child moves, turns and scales with its parent. The draw order (`z`) does not follow the tree, so a child can draw behind its parent.

Parts in a swap group show one at a time. An open jaw and a closed jaw are two parts of one group, so a mouth opens by a swap and not by a change of shape.

### Joints and limits

Each joint can have a range of motion, a limit (D13). `bent cut limits` sets a first limit from each joint's name, with rules taken from Claude's limits for the skunk (`src/cut/limits.rs`, D16). A limit is locked or unlocked. A locked limit stops a pose or a take at its edge. In the app, two yellow lines at the pin show the limit, and Mikey drags them to change it. Each change goes into `plan/limits-log.md`, so Claude can learn his preferences.

A limit is a help for posing, not a rule of the video. The renderer ignores it, and a key can still turn a part past it.

## The scene

A scene (`<scene>.scene.json`) has a length, a number of drawings each second, a seed, the paper, a cast and keys. A cast member is a rig placed on the stage, with its own place, turn, scale and draw order. A background is a rig with one part the size of the stage, low in the draw order. The stage is always the 4K frame, 2,880 by 2,160 pixels, so a scene looks the same at every size.

### The cast

In Cast mode, Mikey adds, moves, scales and stacks the cast members. Delete, or Cast > "Remove the puppet and its keys", takes the picked member out of the cast with all of its keys (bentfables pull request #2). Z puts both back. The stage can be left empty, and it still plays and saves. `bent scene cast remove` does the same for Claude, and both use one rule, `remove_member_json` in `src/puppet/cast/`.

Two more commands are for Claude only (`plan/claude-tools.md`). `bent scene cast turn` turns a whole cast member on its place, because the app has no tool for that turn yet. `bent scene key pose` sets a whole pose in one command, one key for each part, and writes nothing if one part, value or limit is wrong.

### Keys and easing

A key sets one or more channels of one part, or of a whole cast member, at one time. The channels are turn (degrees), move, scale (x and y apart, so a belly can breathe) and show. Each key says how its channel gets there from the key before:

- **step** holds the old value, then jumps.
- **linear** changes at an even rate.
- **inout** starts slow and ends slow. With `p` as the share of the time between the keys that has passed, the value moves by `p × p × (3 - 2p)` of the way (`src/anim.rs`).

### Poses and takes

Mikey makes keys in two ways (D12, D22). A **pose** is set while the scene is paused: he turns, squashes or moves a part, and auto-key (or the K key) makes an inout key at that drawing. A **take** is recorded while the scene plays: from the press of the mouse to its release, the app samples the picked channel at each drawing. The samples are thinned with the Ramer-Douglas-Peucker method to a few linear keys, within half a degree, one pixel or 0.005 of a scale.

Cast mode records no keys while the scene plays. As of December 13, 2026, whether it should is a question for Mikey.

Either way, the result is ordinary keys with a label. The renderer and the game need nothing new, and the same file still makes the same video.

### Claude's copy

When Claude changes a scene that Mikey has open, Claude writes `<name>.claude.scene.json` beside it with `bent scene ... --out` (D21). The app checks the file's time and size each frame. When the copy changes, it opens it as a second session, and a bar offers "My version", "Claude's version", "Take Claude's version" and "Keep mine". Mikey's own file changes only when he takes Claude's version or saves his own (`src/app/claude.rs`, `plan/claude-tools.md`).

## Drawings and frames

The video always has 30 frames a second. A scene draws 30, 15 or 10 pictures a second, so each drawing holds for one, two or three frames: frame `n` shows drawing `floor(n × drawn_fps / 30)`. Only rates that divide 30 are allowed, because other rates, such as 12 or 24, make uneven holds that judder ([[Animating on twos|Background/Animating on twos]]). The default is 15, "on twos", and the skunk video uses 30 (D11).

## Paper and grain

Behind the cast is the paper, a flat grey, and over the whole frame is a grain (`src/grain.rs`). The grain is smooth value noise in three layers, in stage pixels: a fine tooth, soft blotches and long fibers. Each pixel of the frame is multiplied by it. The grain comes from the scene's seed ([[Seeded randomness|Background/Seeded randomness]]), and it is the same in every drawing, so the paper does not "boil". This was a first guess, and an option for grain that changes with each drawing is an idea in `plan/inbox.md`.

## Rendering

The renderer draws each drawing with `tiny-skia` on the processor, with no window and no graphics card. Then `ffmpeg` writes the MP4 with H.264 (libx264), in BT.709 color tags written by the `setparams` filter, because the plain output options did not reach the file in ffmpeg 9.0.2. Without `--master`, it writes a fast draft at 960 by 720. With `--master`, it writes the 4K master at a high quality (CRF 10), so that Mikey's own export after he adds music loses very little (D9).

A 4K render with all of the processor's threads used 1.79 GB of memory, so `bent` uses four threads: 1.38 GB, in the same time. The renderer uses no clock and no random state other than the seed, and it gives ffmpeg its bit-exact flag. Two renders of the test scene gave the same MP4 bytes.

## Tests

`tools/check.sh` runs the format check, the Clippy lints and every test, and CI on GitHub runs it on each push. Some tests are window tests: with the `egui_kittest` crate, they open the real app with no screen, click its menus, and read the saved file. Each window test opens the app on a temporary folder of its own, with its scenes and links to the repo's assets (bentfables pull request #5). Before that, the tests shared the repo's `scenes/` folder. One test's new scene could move the rows of another test's Scene > Open menu, and the click then opened the wrong scene. The test of a bigger copy makes its own source picture from the figure's mask, so it runs on CI with no outside picture (bentfables pull request #3).

## Pictures and licenses

Pictures come only from Pexels, Unsplash (the free photos, not Unsplash+), Wikimedia Commons, Openverse, or Mikey (D5). A picture must allow changes and commercial use: the public domain, CC0, CC BY, the Pexels license or the Unsplash license. NC and ND licenses are never used, and a CC BY-SA picture needs Mikey's yes first (`CLAUDE.md` in the repo). Fill in from Commons keeps the same rules. The [[Picture licenses|Background/Picture licenses]] article explains these terms.

Each picture, model and piece of outside code is in `THIRD-PARTY-NOTICES.md` with its source and license before it is committed. As of December 13, 2026, the list has two public domain pictures (the skunk and the Kurdish man), four Pexels photos, and two CC BY 2.0 leaves from Wikimedia Commons. A video that shows a CC BY picture credits it, for example in the YouTube description: the title, the author, the source, the license, and that the picture was cut out and made grey.

## See also

- [[Cutout animation|Background/Cutout animation]]
- [[Floating-point determinism|Background/Floating-point determinism]]
- [[Georgia fall woods|Bent Fables/Georgia fall woods]]
