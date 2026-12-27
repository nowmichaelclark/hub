# The bear

**The bear** is the player of Broken Friends: an old, classic teddy bear 0.40 m tall, built in code when the game starts and moved by procedural animation instead of a skeleton and animation clips. Mikey set its look from reference photos of a jointed mohair bear with felt pads, a stitched nose and button eyes (decision R17), and asked that the engine make its movement from the surface it moves on and from the limbs it still has (decision R18). This page explains how the bear's shape, fur and movement are made. What happens when the bear tears and loses limbs is in [[Coming apart|Broken Friends/Coming apart]].

## The look

The bear follows the early 1900s style of teddy bear in `plan/bear.md`: a long body with a small hump on the back, long arms that reach past the hips, long thin legs with big feet, a long snout, a stitched black nose and mouth, small black button eyes, round ears, and pale felt pads on the paws and feet. Its fur is short, worn mohair in honey or tan colors. It has joints at the neck, the shoulders and the hips, as a real jointed bear does, and it should feel soft, plush and a little furry, with simple shapes and parts that move easily.

## A shape made in code

Rust makes the bear's meshes when the game starts, so the game needs no model file (`rust/game/src/bear_shape.rs`, row S-119). Each part, such as the body, the head, an ear, an arm or a leg, is a **signed distance field**: a function that gives the distance from any point to the part's surface, negative inside it. Each field is a smooth union of simple shapes, ellipsoids and round cones, using Inigo Quilez's formulas. The Rust crate `fast-surface-nets` then turns each field into a low-poly mesh ([[Surface nets|Background/Surface nets]]), on a smaller grid for small pieces such as the eyes, nose and pads. The crate gives triangles in counter-clockwise order, and Godot treats clockwise triangles as the front, so the code swaps two corners of each triangle. The research looked at Embark Studios' `saft`, a larger Rust library that compiles and meshes distance fields, and did not use it because the bear needs much less.

Building the bear this way has three reasons, given in `plan/bear.md`. Most free models carry a "royalty free" license, which usually does not allow the model file in a public repo. A downloaded model is one piece, while the bear needs separate parts with seams so that a part can come off. And procedural animation needs no artist's skeleton.

Some details are too thin to mesh this way without very small cells and many triangles. The mouth's thread and the seam ring at each joint are made directly as simple tubes with five sides. Pads and eyes are separate pieces that sink into their part, and the code removes the triangles hidden deep inside another piece of the same part.

The sizes come from a small `Recipe` struct: the height, the head size, the length of the snout, the arms and the legs, and the size of the hump. As of December 2026 every bear uses the default values, but the struct exists so that later friends can have other shapes. It is separate from the [[zone recipe|Broken Friends/Zone recipe]], which never changes the bear.

## Fur in one shader

All parts share one fur shader, written in `rust/game/src/bear_model.rs`. It uses no shell fur and no hair cards, because both cost too much on integrated graphics (`plan/bear.md`). Instead:

- A small fur texture is laid on each part by **triplanar mapping** in the part's own space: the texture is projected along the three axes and blended by the surface direction, so it stays on the part while the part moves.
- The vertex color marks what each place is made of: fur, the pale felt of the pads, or the dark thread of the nose and seams.
- A second, larger sample of the texture marks worn places, where the paler backing cloth shows through, so the wear does not repeat as often as the fibers.
- Lambert wrap lighting and Godot's built-in rim light give the soft edge of cloth, and a little noise on the outline makes the silhouette fuzzy.

Each part also has a **wet** value from 0 to 1. Wet fur is darker, flatter, with less contrast between the fibers, less rim light and a little more shine. A part below the water surface gets wet and then dries over time, about 60 seconds in the sun and three times slower in a cave (`rust/game/src/wetness.rs`, row S-163). [[Swimming|Broken Friends/Swimming]] covers how the bear gets wet.

## Animation without a skeleton

The bear has no skeleton and no animation clips. In each physics step, `BearAnim::update` in `rust/game/src/anim.rs` reads where the bear is and gives one transform for each part mesh. Godot's IK nodes need a `Skeleton3D`, which the bear does not have, so all of this is the game's own Rust code. The research run of November 14, 2026 set the method, and rows S-120 and S-122 built it.

The movement code stays in control, and the animation only follows it. This rule and the layered method come from David Rosen's talk "Animation Bootcamp: An Indie Approach" (GDC 2014) about the game Overgrowth. The pose is a sum of layers:

- **The stride wheel.** The distance the bear moves, not the time, turns a wheel. The place on the wheel tells each leg when to stand and when to swing. A fast bear makes longer strides, and its feet are on the ground for a shorter part of each stride.
- **Planted feet.** A standing foot stays at one place in the world, and a ray finds the ground for each step. A foot slips on a surface with low grip and sinks into soft ground.
- **Aim IK.** IK, or inverse kinematics, finds how to turn a limb so that its end reaches a target. A classic jointed teddy bear has no knees or elbows: each limb is one stuffed piece on a disc joint. So the IK only turns the limb at its shoulder or hip toward the target, with a small stretch.
- **The body.** It bounces with the steps, tilts with acceleration, leans with the slope and squashes on a landing.
- **Springs.** The head, the ears, the hump and the paws follow their targets through springs, so the bear is soft and floppy.

## Springs

Every spring is the same **second-order spring** (`rust/game/src/spring.rs`), from the maths in t3ssel8r's video "Giving Personality to Procedural Animations using Math". Three numbers set its feel. The frequency sets how fast the value follows its target. The damping sets whether it swings past the target and back: below 1 it swings, at 1 or more it does not. The first response sets how it starts: at 0 it starts slowly, above 1 it overshoots at once, and below 0 it first moves the wrong way. Tuning these three numbers per part is how the bear gets its plush character without a soft-body simulation.

## The walk in numbers

These numbers are for the row that tunes the walk after the next play (S-126). They are computed from the defaults at commit aeb43d1 (`AnimParams` in `anim.rs`, the speeds in `bear.rs`, a hip height of 0.144 m). The Froude numbers use real gravity, 9.81 m/s²; nobody has compared them with a film of the game.

| | Speed | Froude number | Steps per second | Share of the stride that a foot stands |
|---|---|---|---|---|
| Walk | 1.4 m/s | 1.4 | 7.8 | 30% |
| Jog | 3.2 m/s | 7.2 | 9.7 | 20% (the lower limit in `duty_factor`; the formula gives 17%) |

- **The walk is a run.** A foot that stands for less than half of the stride means moments with no foot on the ground. Two-legged animals go from walking to running near a Froude number of 0.5, which is about 0.84 m/s for legs of this length ([[Body size and gait|Background/Body size and gait]]). The game pulls the bear down harder, at 14 m/s² (`fall_acceleration` in `bear.rs`). With that gravity the walk has a Froude number of 0.97 and the jog 5.1, and the change comes at about 1.0 m/s. Either way, at 1.4 m/s a run is what nature would do too.
- **Small runners stay low.** A model for a leg of 0.1 m at a Froude number of 1 gives a foot 44% of the stride. At the walk that takes a `stance_length` of about 0.16 m in place of 0.11, and the bear would likely look heavier. At the jog the value does nothing until it passes about 0.13 m, because of the limit.
- **Eight steps a second are quick.** The bear at its walk makes 3.9 strides a second. By the formula for four-legged mammals, an animal of 0.3 kg makes the same at its usual trot, and a test in `tumble.rs` keeps the bear's ragdoll between 0.15 and 0.8 kg. So the rate fits a small, light body. If Mikey says that the legs whirl, the ways out are a longer stride or a slower walk, and both are exported values: the stride on `BfBearModel` (`stride_base_m`, `stride_per_speed`) and the speed on `BfBear` (`walk_speed`). S-126 says to change the defaults on `BfBearModel` and to leave `AnimParams::default()` alone.
- **A toddler is a good model for the charm.** New walkers set the feet wide apart, land on the flat foot and keep both feet down for longer.

## Hands and feet on a wall

When the bear [[climbs|Broken Friends/Climbing]], each hand and foot holds one place on the wall (row S-122). When the body moves too far from that place, 5.5 cm in the build, the limb steps to a new hold. A fan of short rays finds candidates, four for a hand and two for a foot, and each hit gets a score from how much it faces the bear, its grip, and its distance. A limb steps only when its partner, the other hand or the other foot, is holding, so the hands and feet move in turn with no timer, and the body hangs from them. The level design needs no climbing points. The research found no open source that covers this for a body that can lose limbs. The closest were the hold planner of *Gibbon: Beyond the Trees* and Rune Johansen's procedural creatures, both described in articles with no code.

## Gaits from the limbs

The limbs that the bear still has choose its gait from a table (`rust/game/src/limbs.rs`). With both legs it walks, with one leg it hops, and with no legs it crawls on its arms, drags itself with one arm or wriggles. The same table sets the speed, the jump and the climbing limits, and both the movement code and the animation read it. The step planner is the same for every gait: it moves the feet in a walk and the paws in a crawl. [[Coming apart|Broken Friends/Coming apart]] explains the table and how limbs are lost.

## Update order

The research set an order for the work of each physics step, so that each layer reads what the one before it wrote: the movement code and its state machine first, then the gait (only when a limb changes), the ground probes, the stride wheel, the step planner for each limb, the body pose, the springs, the IK, the Verlet points of the threads and the tumble, and last the part transforms, the shader values and the events such as dust and stuffing puffs. The research estimated the whole animation at a few tens of microseconds, so it runs on the main thread. Only remeshing a damaged part would use a worker thread.

## Planned, not built

As of December 2026, the research of November 14, 2026 also describes parts that no row has built:

- **Stuffing.** Each part would have a stuffing value from 0 to 1. Less stuffing would make its springs softer and slower, make it droop, and shrink the part a little by remeshing its field on a worker thread. A lost limb's stuffing would also make it weaker.
- **Wet weight.** Wet fur would add mass, up to two and a half times the dry mass for a part that is fully wet, so the springs feel heavier, jumps are lower and climbing costs more stamina. The wet look already exists; the weight does not.
- **Shader wear and stitches.** A wear mask from the convex places of each part's field would show the backing cloth first on the nose, the paws and the belly. Stitches would be dashes along each seam ring that open gaps as the seam health falls. Per-instance shader values would let every part share one material, which still has to be checked in the Mobile renderer.
- **Sewing.** A short stitch animation and new thread in a different color would show where a limb was sewn back ([[Coming apart|Broken Friends/Coming apart]]).
- **Looking ahead.** A forward ray would find the slope ahead, so the bear leans before it reaches a hill.

## Sources

The game repo `nowmichaelclark/brokenfriends`: decisions R17 and R18 in `plan/decisions.md`; `plan/bear.md`; the research notes on the bear's animation and model of November 14, 2026, which this page replaced in December 2026; and the code in `rust/game/src/` (`bear_shape.rs`, `bear_model.rs`, `anim.rs`, `spring.rs`, `limbs.rs`, `wetness.rs`).

The research notes cite these outside sources, which shaped the method. The code is the game's own.

- David Rosen, "Animation Bootcamp: An Indie Approach", GDC 2014, [GDC Vault](https://www.gdcvault.com/play/1020583/Animation-Bootcamp-An-Indie-Approach).
- t3ssel8r, ["Giving Personality to Procedural Animations using Math"](https://www.youtube.com/watch?v=KPoeNZZ6H4s).
- Inigo Quilez, [distance functions](https://iquilezles.org/articles/distfunctions/).
- [fast-surface-nets-rs](https://github.com/bonsairobo/fast-surface-nets-rs), MIT or Apache-2.0.
- Hemisphere Games, [physics-based animation in *Gibbon: Beyond the Trees*](https://hemispheregames.com/2022/03/19/physics-based-animation-in-gibbon-beyond-the-trees), 2022.
- Rune Johansen, [procedural creature progress 2021 to 2024](https://blog.runevision.com/2025/01/procedural-creature-progress-2021-2024.html).
- [Overgrowth source](https://github.com/WolfireGames/overgrowth), Apache-2.0, the stride wheel, springs and layer order in `Source/Objects/riggedobject`; reuse would need its license notice.
- Thomas Jakobsen, [Advanced Character Physics](https://www.cs.cmu.edu/afs/cs/academic/class/15462-s13/www/lec_slides/Jakobsen.pdf), GDC 2001, and the Rain World talk, "Animation Bootcamp", GDC 2016, [GDC Vault](https://www.gdcvault.com/play/1023475/Animation-Bootcamp-Rainworld-Animation), for points at fixed distances.
- WeaverDev, [procedural animation tutorial](https://weaverdev.io/projects/proc-anim-tutorial/), for step triggers and planted feet.
- Chris Hecker and others, [Real-time Motion Retargeting to Highly Varied User-Created Morphologies](https://www.chrishecker.com/Real-time_Motion_Retargeting_to_Highly_Varied_User-Created_Morphologies), 2008, the Spore animation system, for limbs by role and side.
- Godot documentation, [BaseMaterial3D](https://docs.godotengine.org/en/stable/classes/class_basematerial3d.html), for rim light, wrap lighting and backlight. Subsurface scattering works only in the Forward+ renderer, so the bear uses wrap lighting.
- Google, [Filament materials guide](https://google.github.io/filament/Filament.md.html), the cloth model with sheen and wrapped diffuse, an idea for later if the rim light is not soft enough.
- Sébastien Lagarde, [physically based wet surfaces](https://seblagarde.wordpress.com/2013/04/14/water-drop-3b-physically-based-wet-surfaces/), 2013, for wet fur.
- Blender Studio, [cartoon character shading](https://studio.blender.org/blog/cartoon-character-shading-with-geometry-nodes), for noise on the rim and the outline.
- [The making of Shadow of the Colossus](https://lukasz.dk/files/making_of_sotc.pdf), for IK on top of few motions on weak hardware.

## See also

- [[Coming apart|Broken Friends/Coming apart]]
- [[Climbing|Broken Friends/Climbing]]
- [[Swimming|Broken Friends/Swimming]]
- [[Surface nets|Background/Surface nets]]
- [[Procedural animation|Background/Procedural animation]]
- [[Plush squish and secondary motion|Background/Plush squish and secondary motion]]
- [[Teddy bear|Background/Teddy bear]]
- [[Cuteness in character design|Background/Cuteness in character design]]
- [[Springs and smoothing|Background/Springs and smoothing]]
- [[Gaits for a body with missing limbs|Background/Gaits for a body with missing limbs]]
- [[Wet fur, dirt and tears|Background/Wet fur, dirt and tears]]
- [[Art without imported files in 3D|Background/Art without imported files in 3D]]
