# New methods for motion

**New methods for motion** collects ideas from research on movement that could serve Bent Fables, with a verdict for each. All of them end as ordinary keys, so the renderer, the file format and the later player in Broken Friends need nothing new, and the same scene still gives the same video. The tests of December 27, 2026 were small programs outside the app that read the scenes and the code at commit 50ce9c1. Nothing here is in the app.

Mikey asked for scenes that feel natural, with less "cartoon logic" (decision D44). So the ideas from nature come first, and the comic ones last.

| Idea | Where | Verdict |
|---|---|---|
| Leaves and feathers that flutter and tumble | `bent scene effect` | [[In the lab|Lab/Leaves that flutter]]: a clear change of the look for four times the keys. For Mikey's eye |
| Put the end of a movement on the beat, not its start | `bent scene beat` | [[In the lab|Lab/Landings on the beat]]: no gain. The rule of today stays |
| Slow down in the curves | `drift`, takes, camera tracks | Ready to try |
| A smooth curve through the keys of a camera | Scenes with a moving camera | [[In the lab|Lab/Cameras that glide]]: only 17% have a jerk, and the curve did not cure it |
| Uneven, slow sway | `sway`, `breathe` | Small gain |
| The best view for each limb | Recorded or simulated walks | For later |
| Automatic wind-up and overshoot | A command for finished keys | Only for comic scenes |
| Bending a paper part | Tails, grass | Needs a new kind of drawing |
| Models that fill in hidden parts | Cutting | Not allowed (D6) |

## Leaves that fall like leaves

**Now.** A leaf or feather of `effects.rs` sinks at a steady speed while a sine wave moves it from side to side, one and a half swings for each fall, and turns it with the same wave.

**The idea.** A real leaf glides fast through the middle of each swing, almost stops at the turn, rises a little and flips to the other side. Some leaves turn over and over and drift to one side. [[Falling leaves and paper|Background/Falling leaves and paper]] has the equations, about ten lines, with one number that decides which of these happens.

**The test.** A program of the equations gave each of the ways of falling that the paper reports: fluttering at 1.1, tumbling at 1.25 to 1.45, both by turns at 1.6, and no pattern from 2.0 to 2.6. In the flutter, the speed varied from 0.25 to 2.1 units, and the leaf was rising during 30% of the time. A step of 0.2 units gave the same swing as a step of 0.02. Thinned with the Ramer-Douglas-Peucker method, as takes are, one swing needs about 17 linear keys, against 8 steps for a whole fall now.

**How to use it.** Draw the number for each leaf from the scene's seed: 1.02 to 1.15 for leaves that flutter, 1.24 to 1.32 for a few that tumble (lighter ones swing too fast at the pace of a scene, as the lab found), larger for feathers that hardly turn. The angle to the ground gives the turn of the picture. A leaf that tumbles would show its edge, so its height on the picture can shrink with the cosine of a slow second turn. At 15 drawings a second the fast flips fall between drawings, so a scene with leaves looks better at 30.

**The cost.** More keys. The scenes already hold 1.3 million linear keys, nearly all from effects, so the size of a scene file is the thing to watch.

## The beat belongs to the end

**The find.** `hits` in `beat.rs` takes any sudden change of speed as a hit, so the start of a jump counts as much as the landing, and `snap` puts both on half beats. In a listening study, people felt that a movement fits the music when a hand or foot comes to its end or passes its lowest point on the beat. The start of a movement never fitted ([[Timing of natural movement|Background/Timing of natural movement]]).

**The test.** A simple copy of the rule, for the figures' own keys in 364 scenes, found that 46% of the sudden changes were a slowing down, 37% a speeding up and 17% a turn at nearly the same speed.

**Tested in the lab, and dropped.** On 364 scenes no more landings came to the beat, because a landing and a start hardly ever compete for one place ([[Landings on the beat|Lab/Landings on the beat]]).

**The idea.** Give a hit that slows a figure down its full strength and one that speeds it up a third of it, so that landings are chosen first when they compete for a place. A cut of the camera stays as it is.

**What to measure.** How many landings lie within 50 ms of a half beat before and after, and Mikey's eye on five scenes in both versions.

## Slow in the curves

A hand, a fish or a bird goes slower where its path bends. The speed falls with the cube root of the curvature: a bend that is eight times tighter is passed at half the speed. Eleven lines on the background page turn any drawn path into times. The formula for other shapes than an ellipse was checked here by a search for the smoothest movement, and agreed to three decimals.

In the app it would be a button, "Even out the time", for a picked move channel: the places stay, and only the times of the keys change. For a movement that starts and ends at rest, the ease `10p³ - 15p⁴ + 6p⁵` is a little softer than the present `inout` (`3p² - 2p³`). The two never differ by more than 5.4% of the way, so a new ease is not worth a change of the format.

## Sway

`sway` writes the same lean to the left and to the right, and `breathe` the same breath each time. People and plants do not repeat exactly. Two cures use only the seed: change the size and length of each swing by up to 15%, and add slow [[noise|Background/Pink noise and smooth randomness]] of a few pixels. In a study with a simulated runner, people preferred a disturbance of about 17% of the movement to none.

## Later

- **A walk for a figure from the side.** If a puppet should ever follow recorded steps, the program of [[Animating a drawn figure by program|Background/Animating a drawn figure by program]] picks the view for arms and legs separately and copies only the angles, which are the turn keys of a rig. Sources of recordings would need a free license.
- **Overshoot for finished keys.** The filter of [[Automatic anticipation and follow-through|Background/Automatic anticipation and follow-through]] adds a wind-up and an overshoot to any channel. With a width of 0.12 s and strength 1, a move of 0.6 s first goes back by 10%, then runs past the end by 10%, and lasts 0.17 s longer at each end. It suits a comic scene and is wrong for a quiet one.
- **Bending.** The same page has a closed formula that bends a picture by a few points. The renderer draws whole pictures with one turn and scale each, so a bend needs a grid of small triangles. A tail cut in three parts, each following the one before with a delay, gives most of the look with the present rig.

## Not for Bent Fables

Newer systems split a picture into layers and paint what was hidden, or make whole paper figures from text. The pictures of Bent Fables are never AI-made (D6), so these are only worth knowing.

## Related pages

- [[How it works|Bent Fables/How it works]]
- [[Cutout animation|Background/Cutout animation]]
- [[Georgia fall woods|Bent Fables/Georgia fall woods]]

## Sources

The tests of December 27, 2026, described above. In the repo `nowmichaelclark/bentfables` at commit 50ce9c1: `src/effects.rs`, `src/beat.rs`, `src/moves.rs`, `src/anim.rs`, `plan/decisions.md` and the scenes in `scenes/`.
