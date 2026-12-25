# Coming apart

**Coming apart** is how the teddy bear of Broken Friends takes damage: it has no health bar and no fall damage, but its seams fray and tear, its limbs can dangle on a thread and fall off, and a bear with fewer limbs moves in a different way. A hard hit also makes the bear tumble as a ragdoll. Mikey decided that the bear comes apart as a real teddy bear would, that lost limbs do not mean death, and that a bear without legs can still crawl and climb (decision R12). Rows S-114 and S-122 built it in November 2026. How [[the bear|Broken Friends/The bear]] is made and animated is on its own page.

## Seams

Each of the four limbs has a seam where it joins the body, with a **seam health** from 0 to 1 (`rust/game/src/tear.rs`). The health sets the seam's stage:

1. **Intact**, above 0.7.
2. **Frayed**, from 0.4 to 0.7. The joint is a little looser.
3. **Torn**, from 0.1 to 0.4. The limb droops, and stuffing puffs out of the seam on hits.
4. **Dangling**, above 0 and below 0.1. The limb hangs on a thread and counts as missing for movement. The thread wears as the bear moves.
5. **Detached**, at 0. The limb falls off and stays in the world.

A looser seam also gives the limb's joint wider limits in the ragdoll, so a torn bear tumbles more loosely than a new one.

## What tears a seam

Seams tear in two ways: from hits while the bear tumbles, and from some obstacles. During a tumble, described below, the game measures each hit itself. A hit is the change in a limb body's velocity in one physics step, minus what gravity alone would do, so it needs no contact signals from the physics engine. A hit slower than a set speed does no harm, and each meter per second above it takes health away. The defaults in `TearParams` are 11 m/s and 0.05 of health for each m/s above it. A dangling thread loses 0.004 of health for each meter the bear moves, so a hanging limb drops off after a while.

Some obstacles tear seams on purpose (decision R23, `rust/game/src/obstacles.rs`). Thorns snag and slow the bear, and they wear a seam while it moves through them fast enough. Rows of rock teeth tear a seam when the bear crosses them above a set speed. A falling rock can pin a limb: a bear that waits loses some seam health, and a bear that pulls for long enough tears the limb off.

## Tumbling

A hit of 8 m/s or more, or a slide off a wall at 3 m/s or more, makes the bear **tumble** (decision R11, `rust/game/src/tumble.rs`). The game then builds a ragdoll: a set of bodies joined by joints that the physics engine moves with no animation. It has six Jolt rigid bodies, one each for the body, the head and the four limbs, with the ears staying on the head (`rust/game/src/ragdoll.rs`). Cone-twist joints join them. Each body's capsule comes from the size of its part mesh, and its mass from its volume at 120 kg per cubic meter, about 0.4 kg for the whole bear. The parts do not collide with each other. While the ragdoll exists, the animated bear is hidden and the ragdoll shows the same meshes.

The ragdoll starts to spin in proportion to the bear's speed, up to a limit. The bear gets up once the body has been at rest for a short time, or after 4.5 seconds even if it still moves, and it faces the way the ragdoll ended up. The game builds the ragdoll from the bear's pose at the moment of the fall and removes it when the bear stands, an approach the research also found in the open-source Drop-In Ragdoll project.

The research run of November 14, 2026 proposed a cheaper default: a fake ragdoll of Verlet points that is always on, with a partial physics ragdoll only for knock-downs. Godot's own ragdoll system can simulate only some bones and blends physics with animation through an Influence value, with 6 to 10 capsule bodies suggested. The research found no measured numbers for Jolt ragdolls on integrated graphics. The build used the Jolt ragdoll for the whole tumble, built from the bear's parts because the bear has no skeleton, and kept Verlet points for the dangling limb.

## Jolt facts the ragdoll relies on

Row S-114 read the Godot source and documentation on November 14, 2026, on Godot's main branch rather than the 4.7.1 release. The general problems of joints and solvers are on [[Ragdoll joints and solver stability|Background/Ragdoll joints and solver stability]], and the differences between the two physics engines on [[Jolt Physics in Godot|Background/Jolt Physics in Godot]].

- **Joints.** The Jolt module supports all five Godot joint types. A cone-twist joint becomes a Jolt swing-twist constraint, whose twist axis is the joint's local X axis. Its swing and twist spans work, but its bias, softness and relaxation are ignored. A pin joint is a ball joint with no limits.
- **Fast motion.** Turning on continuous collision detection gives a shape cast along the motion, so fast turns can still pass through thin things ([[Tunneling and CCD|Background/Tunneling and CCD]]).
- **Small bodies.** Jolt expects bodies 0.1 to 10 m long, and the bear's parts are 0.03 to 0.2 m. A project setting for the collision margin helps small shapes. The headless tests showed no problem, but this was not checked on Mikey's laptop.
- **Layers.** Two bodies collide if the mask of one has the layer of the other, as in Godot Physics. By default a joint stops collision only between its own two bodies, so the bear's parts use their own layer instead.

## A limb on a thread

A dangling limb is a chain of six **Verlet points** (`rust/game/src/verlet.rs`). A Verlet point stores its last position instead of a velocity, and fixed distances join neighboring points. This is the method of Thomas Jakobsen's paper "Advanced Character Physics" (GDC 2001, see [[Verlet and position-based dynamics|Background/Verlet and position-based dynamics]]), also used for the creatures of *Rain World*. The first point is the socket on the body, the next points are the thread, and the last two are the ends of the limb, so the limb swings and trails behind the bear at almost no cost.

## Lost limbs

When the thread breaks, the limb becomes a Jolt rigid body that falls and rolls (`rust/game/src/lost_limb.rs`). Once it is at rest, it freezes as a static body, so it stays in the world at almost no cost. Lost limbs get extra damping, because without it a test capsule rolled 12 m down a steep slope and did not stop. The world keeps at most 12 lost limbs by default, and the oldest go first.

The bear can **sew** a lost limb back on. When it stands still within 0.25 m of the limb for one second, the limb returns to its socket with a new seam at full health. The research notes plan a short stitch animation and new thread in a different color for later.

## Moving with fewer limbs

The limbs that still work, those on the body and not dangling, choose the bear's gait from a table (`rust/game/src/limbs.rs`):

- **Two legs:** the bear walks. Without both arms it walks more slowly.
- **One leg:** the bear hops, slower for each missing arm, with a longer stride. Without arms its jump is smaller, because it cannot keep its balance.
- **No legs, two arms:** the bear crawls on its belly and pulls with its arms.
- **No legs, one arm:** the bear drags itself with the one arm.
- **No legs, no arms:** the bear wriggles, very slowly.

A bear with no legs cannot jump. The same table sets the climbing limits. A bear with no arms cannot climb a wall, a bear with one arm can hold only less steep surfaces, and missing an arm or a leg makes climbing cost more stamina. The movement code and the animation both read the table, so the bear moves and looks the same way. Each value is a tuned number that sessions change from Mikey's notes (decision R10).

## Why it works this way

Decision R12 turns damage into play. A fall does not end the game, it changes how the bear moves, and the player can recover by finding the limb and sewing it on. Decision R11 asked for some ragdoll physics but warned that the game must run on very low-end computers. So the ragdoll exists only during a tumble, a lost limb freezes once it settles, and a dangling limb is a handful of Verlet points instead of a physics body. As of December 2026 the bear still starts again at the zone's start point when it dies (decision R16).

## Sources

The game repo `nowmichaelclark/brokenfriends`: decisions R10, R11, R12, R16 and R23 in `plan/decisions.md`; `plan/bear.md`; the research notes on tumbling and on the bear's animation of November 14, 2026, which this page and [[The bear|Broken Friends/The bear]] replaced in December 2026; and the code in `rust/game/src/` (`tear.rs`, `tumble.rs`, `ragdoll.rs`, `verlet.rs`, `lost_limb.rs`, `limbs.rs`, `obstacles.rs`, `bear.rs`).

The research notes cite these outside sources. The code is the game's own.

- Thomas Jakobsen, [Advanced Character Physics](https://www.cs.cmu.edu/afs/cs/academic/class/15462-s13/www/lec_slides/Jakobsen.pdf), GDC 2001.
- Rain World, "Animation Bootcamp", GDC 2016, [GDC Vault](https://www.gdcvault.com/play/1023475/Animation-Bootcamp-Rainworld-Animation).
- Godot documentation, [Ragdoll system](https://docs.godotengine.org/en/stable/tutorials/physics/ragdoll_system.html) and [Using Jolt Physics](https://docs.godotengine.org/en/latest/tutorials/physics/using_jolt_physics.html).
- [Drop-In Ragdoll](https://github.com/debugalot/drop-in-ragdoll), MIT, studied only.
- Active ragdoll examples for Godot, all MIT and studied only: [ImmersiveRPG/ExampleRagdoll](https://github.com/ImmersiveRPG/ExampleRagdoll) (breakable limbs), [CBerry22/Active-Ragdoll](https://github.com/CBerry22/Active-Ragdoll---Physics-Animations-in-Godot-4.0) (physical bones driven toward animated poses), [TjhaiME/Godot-Active-Rigid-Ragdoll](https://github.com/TjhaiME/Godot-Active-Rigid-Ragdoll) (a wobbly body from joints only) and [PiCode9560/Godot-4-Active-ragdoll](https://github.com/PiCode9560/Godot-4-Active-ragdoll).
- [DanilKhmyrov/godot-active-ragdoll](https://github.com/DanilKhmyrov/godot-active-ragdoll), a crawl for missing limbs with cone and hinge joints and motors; its license was not confirmed, so it was studied only.

## See also

- [[The bear|Broken Friends/The bear]]
- [[Climbing|Broken Friends/Climbing]]
- [[Swimming|Broken Friends/Swimming]]
- [[Ragdolls and dismemberment in 3D|Background/Ragdolls and dismemberment in 3D]]
- [[Teddy bear|Background/Teddy bear]]
- [[Health and injury in games|Background/Health and injury in games]]
- [[Getting up after a fall|Background/Getting up after a fall]]
- [[Gaits for a body with missing limbs|Background/Gaits for a body with missing limbs]]
- [[Cloth, thread and seams|Background/Cloth, thread and seams]]
- [[Buoyancy and drag in game physics|Background/Buoyancy and drag in game physics]]
