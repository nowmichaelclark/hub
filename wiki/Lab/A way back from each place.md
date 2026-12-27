# A way back from each place

**A way back from each place** is an experiment on the worlds of Broken Friends (December 27, 2026). Falling is easy and climbing has a limit, so a world can hold places that the bear can enter and not leave. The game's own checks do not look for them. The experiment did, in 100 seeded worlds, and found such places in 99. Nearly all are caves whose only way in is a hole in the ground over a shaft that is too high to climb. A small change to the generator, tested in the lab's copy, left 12 of 170 such places in 20 worlds.

## The question

The yes was fixed beforehand: a trap of 4 square meters or more in at least one of ten seeded worlds, at least eight of ten looked-at traps real, and a check that costs less than making the world. A **trap** here is a place to stand that the bear can reach from the start and from which no way leads back.

## What the bear can do

These numbers are in the game's code at commit 4dfe215:

- It walks on ground up to 50 degrees and climbs from there up to 110 degrees, 20 past upright. It cannot hold anything steeper, such as a roof.
- It climbs 0.7 m a second. A full stamina lasts 30 s on an upright wall, so **one breath is about 21 m**. On a wall of 50 degrees it lasts 100 s.
- Stamina comes back on ground that it can stand on, in 3 s, and while it floats in deep water.
- Its grip is full on rust rock and 0.85 in caves. On ash rock it slips a little, which brings a breath down to about 15 m. River sand does not hold it.

Five things were assumed. The bear has all four limbs. No obstacle, loose rock, wind or smoke is in the way. A fall goes straight down and does no lasting harm. A jump goes half a meter up and 1.5 m over. The ground behind the ring of smoke does not count.

## How it works

The ground of a zone is 4.2 million samples, and the walls of its caves are a mesh of 0.2 to 1.6 million triangles. Each one is a node, and neighbors are linked. A step up a wall costs stamina, a step down or on the flat costs none, and each place to rest fills it up again. A fall is a link in one direction.

One search runs forward from the start and marks what the bear can enter. A second one runs backward from the main land and marks from where it can return. What has the first mark and not the second is a trap. Each search is the usual one for shortest ways, with the stamina since the last rest as its length and 21 m as its end.

## Results

| | 100 seeded worlds |
|---|---|
| Worlds with a trap | 99 |
| Traps in a world | 7 in the middle world, 20 at most |
| Part of the cave floor with no way back | 6% in the middle world, 84% at most |
| Traps in caves | 752 of 766 |
| Of the traps whose cave is known, those with only holes in the ground as mouths | 653 of 678 |
| The wall is too high | 570, in the middle 1.29 breaths, or about 27 m |
| No wall that can be held | 196 |

There are two shapes. In the first, a straight shaft of 22 to 60 m ends at the floor of a cave. In the second, the shaft opens in the middle of a wide roof, as in a lava tube, and no wall leads up to it.

The generator means to leave a way back. A comment beside the drop holes says "Straight walls: the bear climbs out again", and the pits that widen downward get a second, straight shaft beside them. But the depth is drawn without a look at the 21 m.

The plain zones have the second shape at a larger size. In five of nine, deep halls with no way back hold 11 to 27 percent of all cave floor. In the one that was looked at, the passage from above ends in the roof of the hall.

Two more things turned up:

- **Steps in one direction on open ground.** In seven of the 100 worlds the bear can go down to a part of the land, 0.9 to 70 hectares, and not come back up. Nobody is locked in there, but the rest of the world is lost. In world 10 it is 45 percent of the ground to stand on, and the easiest wall is only 2 percent too high.
- **Starts on a rock.** In two worlds (1 and 5) the bear starts on a rock that it can leave and never climb again. That does no harm.

## Is it true?

- **The game's own climbing code was let loose in the traps.** `climb.rs`, with the walls of the lab's mesh, tried up to 400 climbs from each of 56 traps in eight worlds, half along the best way of the search and half at random. It got out of none. In places that the search calls hard but open, a simple driver got up 74 of 103, and used nearly the stamina that the search had said (0.81 against 0.82 in one of them). So the search is a little kind to the bear. The true number of traps is more likely higher than lower.
- **Pictures.** 16 of 16 traps looked real from the side and from above.
- **What stays open.** 97 of the 570 walls that are too high need less than 1.1 breaths. There a good player, or a jump at the right moment, may get out. Loose rocks at the foot of a shaft were left out, and could help or hinder. Nobody has tried it in the running game.

## A check that is cheap enough

The full search takes longer than the world itself, so it failed the third part of the yes. A second version looks at the caves alone and takes the open ground as free. In 20 worlds it found all 155 cave traps of the full search, and 15 more in caves that the full one could not enter. It takes about a tenth of the time of the zone and its cave meshes, 3 percent where the caves are small and 26 where they are largest. The goal was less than a tenth, and six worlds of 20 miss it.

## A cure

The change goes into the generator, at the end of digging a cave. If all its mouths are holes in the ground, each shaft gets two things:

- **A crack in the roof.** If the foot of the shaft stands free in a room, a crack 2.4 m wide runs from the nearest wall of the room to the shaft, up to 3.5 m over the roof. The room's wall then goes on upward as the end wall of the crack.
- **Ledges.** A shaft of 17 m or more gets a ledge at least every 12 m. The wall above each one leans back to the shaft over the whole height up to the next.

| 20 worlds | Before | After |
|---|---|---|
| Traps | 170 | 12 |
| Area of the traps | 101,293 m² | 8,480 m² |
| Worlds with a trap | 20 | 8 |
| Triangles of the caves | | 0.8% more |
| Time to make the zone (6 worlds, twice) | 37.9 s | 37.8 s |
| Time to make all cave meshes, in the background | 17.2 s | 18.5 s |

The cured shafts can be climbed. The same simple driver got up 45 of 67 hard stretches in the caves that had been traps, and 41 of 60 elsewhere. The game's audit of the caves and the tunnels counts almost the same faults in ten worlds. Closed tunnels, double faces and open edges stay as they were. The two rules on the rims of mouths count 1.1 and 0.5 percent more (893 for 883, and 3,143 for 3,127), since the topmost ledge comes close to some rims. The yes for the cure had asked for no rule to get worse, so this part is missed by a little.

![Two caves of worlds 3 and 2 from the side and from above, each before and after the change: red floors have no way back, green ones have one, and blue is the open sky](way-back.jpg)

The rest are three round chambers with a floor far below their shaft, one hall of pillars, five narrow slits and three small dens. Two of the round chambers, in one cave, were left out by the rule, since that cave also has mouths in a hillside. The great halls of the plain zones are made by other code and are not cured.

### What went wrong first

The first ledges were small niches with a roof of their own. The search was content, and nearly as many traps were gone. But the climbing code got up only 39 of 71 stretches there, against 45 of 67 with the open ledges. It fell off mostly two or three meters above a niche, where the bear had to get round the edge of the niche's roof. A search over triangles does not see that a corner is awkward. Without the second test the cure would have looked finished.

A later look at the search itself found another fault. It took the next floor straight below as the end of a fall, also when that floor belongs to another cave with rock between the two. That was 3 percent of the falls. With them taken out, the 20 worlds still have 170 traps, and their area is 99,236 m² in place of 101,293. One trap of 2,274 m² in world 1 was a hall that the bear never enters. The numbers above are from the runs before this was put right.

## For the game

- The patch is `lab/patches/new-worlds/ways-back.patch`, for commit 4dfe215. It changes the caves of each seed, so it needs a new version of the recipe and new stored fingerprints.
- The cheap check is `lab/src/ways_quick.rs`. It could become a rule of the audit.
- If a cave without a way back is wanted now and then, for example as a danger with a sign, it should be a choice of the recipe and not an accident of the depth.
- A hand on the pad is the last test: seed 3, the drop hole at x = 529, z = -165, whose shaft is 65 m high.

## Repeat it

`lab/setup.sh`, then in `lab/`: `cargo run --release --bin way_back 1-10` for the full search, `--bin way_quick 1-20 where` for the cheap one, `--bin way_climb 3` for the climbing code and `--bin way_look 3 .` for pictures. For the cure, `git -C work/bf apply ../../patches/new-worlds/ways-back.patch` first. The output is in `lab/results/`, in the files that begin with `e20`.

## Related pages

- [[Lab]]
- [[Cave shapes in code|Broken Friends/Cave shapes in code]]
- [[Checking generated worlds|Background/Checking generated worlds]]
- [[Hills that matter to the walk|Lab/Hills that matter to the walk]]
- [[Rooms that no one can reach|Lab/Rooms that no one can reach]]: the other half of the question, rooms with no way in.
- [[A rope with a spike|Lab/A rope with a spike]]: another way out of a hole.
- [[Expert guide to procedural generation|Hub/Expert guide to procedural generation]]

## Sources

- The runs of December 27, 2026, with rustc 1.100.1 and the release settings of the game.
- The game's code at commit 4dfe215: `bear.rs`, `climb.rs`, `terrain.rs`, `caves/kinds/`.
