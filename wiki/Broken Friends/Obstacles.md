# Obstacles

**Obstacles** in Broken Friends are seeded dangers and helps that the world generator places in each zone: crumbling crust, rolling stones, gusts, steam vents, stepping stones that vanish, updrafts, sinking sand, and three kinds that can rip off the bear's limbs. Mikey asked for procedurally generated obstacles of many kinds, inspired by Fall Guys but made for one player, where some can rip limbs off and some help the player (decision R23). Rows S-127, S-128 and S-129 built eleven types in November 2026.

## A small bear in a big world

The bear is 0.40 m tall, so ordinary things become obstacles at its scale: a pebble rolling down a slope is a boulder, a gust is a storm, a thorn bush is a forest of spikes. That lets every obstacle be natural and fit the world without buildings, which matches the rule that the natural world comes first (decision R6). Machines such as gears, fans and presses are left for later, with buildings.

## Lessons from Fall Guys

The plan took these lessons from an article about Fall Guys that Mikey shared (`plan/obstacles.md`):

- **Readable from far away:** the player sees a danger and its timing before arriving.
- **Physical reactions:** obstacles push, launch and knock over, and falling over is part of the fun.
- **A good hit can help:** the same thing can knock the bear back or, with good timing, throw it forward.
- **No pure luck:** avoid hidden information.

From these came the fair rule of the game: there is always a way through or around, and a tell, such as shaking, dust, a sound or a color, comes before each danger.

## The eleven types

**Dangers**

- **Ash crust:** a pale, cracked disc over a shallow pit. When the bear walks on it, it shakes for a moment and then falls, and the bear can climb out.
- **Rolling stones:** at the top of a gully, a few stones shake with dust and then roll down one after another, in waves. A hit throws the bear down the slope.
- **Gust:** wind blows along a narrow pass in a rhythm, after dust shows that it is coming. A bear in the air gets more of it.
- **Push vent:** a leaning mound builds up steam and then blows, throwing the bear to one side and wetting its fur.
- **Sinking sand:** a dark patch of riverbed sand with rings. A bear that stands on it sinks and slows, but it can always walk out.

**Helps**

- **Launch vent:** a yellow mound at the foot of a steep face that throws the bear up to the ledge above.
- **Stepping stones:** four stones cross a trench and take turns being solid. A stone blinks and shakes before it vanishes, so a good hop crosses. The bear can also walk around the trench.
- **Updraft:** a column of warm air over very hot rock that lifts a bear in the air and lets it fall slowly near the top.

**Limb rippers**

- **Thorn snag:** a dead thorn bush that slows the bear. A walk through it is safe, and a jog wears a seam until it tears.
- **Rock teeth:** a row of sharp stones across a steep slope. A slide or fall over them above a set speed damages a leg's seam once for each pass.
- **Falling rocks:** at the foot of a steep face, dust falls on a spot before a rock lands there. A bear caught under it is pinned by one limb. It can wait until the rock breaks, losing some seam health, or pull free and leave the limb behind to sew on later.

How seams wear, tear and come off is on [[Coming apart|Broken Friends/Coming apart]].

## How the generator places them

After the terrain is made, `bf-worldgen` searches a coarse grid of the heightmap for places that suit each type: flat ground, gullies from the drainage, passes, hot rock, steep faces with a ledge, riverbed sand and the feet of cliffs. A gully is where the rain from 600 to 20,000 m² drains, followed downhill for 12 cells, and a ledge is found by a ray of height samples from flat ground to a face of 48 degrees or more with a flat top. A hash of each cell and the seed gives a random order, and a distance rule keeps obstacles apart. The search takes about 0.3 s for each zone (`game/systems/obstacles.md`). A zone has about 340 obstacles. None stands in water, within 2 m of it, or at a cave mouth. None is nearer than 18 m to the start, the number and difficulty grow with the distance, and the nearest obstacle of each type is easy. Each obstacle is data: a type, a place, a size, a rhythm and a difficulty, all set by the seed. The [[Zone recipe|Broken Friends/Zone recipe]] is meant to change these numbers for each zone, but as of December 25, 2026 it does not touch the obstacles yet (row S-223).

## How they move

The obstacles use no physics bodies for their motion. Gusts and vents are functions of time, a rolling stone is a point that follows the slope of the heightmap, and a hit is a distance test. So the same steps always give the same result, and unit tests cover the logic (`ObstacleSim` in `obstacle_sim.rs`). Wind is added to the speed the bear moves toward rather than applied as a force, because the bear's ground control would cancel a force in one step. A separate node, `BfObstacles`, draws them and passes wind, lift, slowdown and hits to the bear. All the dust and steam puffs share one MultiMesh, and all obstacles together cost about six draw calls plus one for each nearby crust and sand patch. As of December 2026 their frame time had not yet been measured on Mikey's laptop.

## What stays open

As of December 2026, two questions from the build of November 14, 2026 are open. A pit needs the heightmap to dip, so holes smaller than a heightmap cell need another method, such as a mesh layer or the signed distance field of the [[caves|Broken Friends/Caves]]. And Jolt bodies for the rolling stones would cost more than points that follow the slope, but they would bounce and stack; the build planned to look at this again once the ragdoll existed ([[Coming apart|Broken Friends/Coming apart]]).

The crumbling floor that drops the bear into a cave (row S-172) is not built. It can use the method of the ash crust: a hole that is made with the world, under a lid. [[Unverified lines of the plan|Broken Friends/Unverified lines of the plan]] says why this is simpler than a hole that opens in play, and [[Changing terrain while a game runs|Background/Changing terrain while a game runs]] has the general rules.

## How they are tested

The playtest recorder logs every tell, hit, push, launch, fall, snag, tear and pin as an event with the obstacle's type, and the report counts them by type. The autoplay tour visits one obstacle of each type on each test seed. Both are on [[Playtest recorder and autoplay|Broken Friends/Playtest recorder and autoplay]].

## Sources

The game repo `nowmichaelclark/brokenfriends`: decisions R6 and R23 in `plan/decisions.md`; `plan/obstacles.md`; `game/systems/obstacles.md`; the build note of row S-127 of November 14, 2026, which this page replaced in December 2026; and the code in `rust/worldgen/src/obstacles.rs`, `rust/game/src/obstacle_sim.rs` and `rust/game/src/obstacles.rs`. The research run that built the obstacles did not search the web, and the Fall Guys article itself is not linked in the repo.

## See also

- [[Coming apart|Broken Friends/Coming apart]]
- [[Zone recipe|Broken Friends/Zone recipe]]
- [[Climbing|Broken Friends/Climbing]]
- [[Telegraphing hazards|Background/Telegraphing hazards]]
- [[Difficulty and flow in games|Background/Difficulty and flow in games]]
- [[Obstacle courses in games|Background/Obstacle courses in games]]
- [[Fairness in physics games|Background/Fairness in physics games]]
- [[Particles on a budget|Background/Particles on a budget]]
