# Rooms that no one can reach

**Rooms that no one can reach** is an experiment on the caves of Broken Friends (December 27, 2026). It fills the real air of each cave from its mouths, like water, and looks where the water does not come. In 96 seeded worlds it found two sealed halls about 95 and 112 m wide, a sealed den and a sealed corner of a maze. The game's own check misses the halls and the den. Four small causes stood behind these and behind 11 closed tunnels in three worlds. A patch cures them and adds the new check to the world audit.

## The question

The world audit has a rule for cave ways, `cave_way_closed`. It goes along the middle of every tunnel in the plan of a cave and asks at nine points around it whether one is air. It does not look at rooms, at shafts or at rock that is in no plan. Two stricter ways were tested, each with a yes that was fixed beforehand:

- **The narrowest spot:** the largest ball that gets from one mouth to another. Yes: in 40 worlds or more it finds a pair of mouths where the bear does not fit though the game's check calls all tunnels open, and it takes less time than making the world.
- **Counting loops:** the pieces and loops of the real air must equal those of the plan. Yes: they do in 9 of 10 caves without pillars, and 9 of 10 caves that are damaged on purpose change the count.

## The narrowest spot

Every cell of air gets its distance to the nearest rock. Then the cells are joined from the widest to the narrowest, until both mouths are in one group. The last cell is the narrowest spot of the best way ([[New methods for the generator|Broken Friends/New methods for the generator]] has the idea). Spots under 1.3 m were measured again with points 0.2 m apart.

**No fault found between mouths.** 48 worlds had 1,884 caves, and 870 of them have two mouths or more. No two mouths of a cave were cut off from each other.

| Radius of the narrowest spot | Caves |
|---|---|
| under 0.5 m | 3 |
| 0.5 to 1 m | 150 |
| 1 to 2 m | 554 |
| 2 m and more | 163 |

The bear is 0.4 m tall and 0.22 m wide, and the narrowest spot of all had a radius of 0.35 m, in a maze. So the bear fits between all mouths. The camera may not: it stands behind the bear, and in every sixth cave the best way has a place less than 2 m wide.

On average a cave took 168 ms for the game's field, 34 ms for the distances and 7 ms for the joining. That makes 8.2 s for a world, against 10 s for making it, but in 11 of the 48 worlds with a huge cave it took longer than making the world. The second look is not in these times.

## Counting loops

**No.** The loops of the air were those of the plan in 583 of 666 caves without pillars, 88 percent. In 517 of them, 78 percent, the air was also in one piece. Halls, arches and streams have most of the other loops. A likely reason is that rough walls make small arches of their own and that tunnels touch which the plan keeps apart.

Then caves were damaged on purpose 488 times, in the small and middle caves of 35 worlds:

| Check | Notices a plug of rock in a tunnel, of 311 | Notices a new hole between two tunnels, of 177 |
|---|---|---|
| Pieces and loops | 255 | 155 |
| Rooms that a mouth still reaches | 118 | 0 |
| The game's nine points | 311 | 0 |

The count saw 84 percent of all damage, under the 90 that was asked for. It is the only one of the three that sees a hole at all, but it does not say where. The game's check saw every plug, but it could not miss: the plugs were made in the middle of a tunnel, where it looks. A plug in a loop leaves every room in reach, so the middle row is low by nature.

## Where the water does not come

The middle row gave the useful idea. In the 48 worlds a few rooms had air and yet no way to them, so the check was made faster and run over 96 worlds, with 3,766 caves. It starts at the mouths and goes from point to point, 1 m apart, reading the field only where air goes. Where a room stays dry, a second flood with points 0.25 m apart feels along the walls of its air for a crack.

![Cuts through four caves in pairs, today and with the cure: two halls under a hall that are gone, a tunnel under a lake island that is open, a den joined to its shaft, and a maze that goes through a sponge](sealed-rooms.png)

White is air and gray is rock. Each picture holds a cut from west to east and one from north to south.

| World | What is closed | Seen by the game's check | Cause |
|---|---|---|---|
| 52 | two halls, about 95 and 112 m wide, 20 to 30 m of rock over them, a small tunnel that starts there, and an alcove elsewhere | no | The side rooms of a hall move down where the ground above is low. These two went down through the floor. |
| 15 | a den under a shaft | no | The pile of rock at the foot of the shaft fills it. |
| 94 | nine tunnels in two neighbor caves, one corner sealed | yes, the tunnels | The sponge around another cave fills them. A sponge knows only the tunnels of its own cave. |
| 5 | 14.5 m of a deep tunnel | yes | The island of a lake is a whole ball of rock, 20 m high. Its lower half fills a tunnel under the lake. |
| 12 | a squeeze in a tunnel | yes | A block of rock from another cave lies in it. |

## The cures

- **Halls:** a side room that would lie under the floor of its hall is not made.
- **Piles:** no stone may touch the middle of a shaft, down to 1.5 m over its floor. The rest of the pile stays.
- **Neighbors:** at the end, each sponge gets a lane for the tunnels of other caves, and blocks and pillars in them go away, with every block that lay on them.
- **Islands:** only the upper half of the ball is rock.

| 96 worlds | Today | With the cures |
|---|---|---|
| Worlds with a closed tunnel or a sealed room | 5 | 1 |
| Closed tunnels, of 22,086 | 11 | 0 |
| Sealed rooms and joints of the plan | 7 | 1, the alcove, 7 m wide |

The plan of the caves changed in 2 worlds of 96, those where a hall was not made. The rock changes in more: under every lake island, and in a closer look at seven worlds 0 to 7 of 116 to 1,102 stones went away in each. Making the caves took as long as before, 0.1 to 0.2 s. The 41 tests of the caves and the 16 of the dunes and the audit that run without the long gates pass with all patches, as they do without them.

## What went wrong first

- **Shafts along the plan.** The first try only added the shafts to the game's rule. It called about 40 of 96 worlds broken, and nearly all of that was false, because the plan draws a line from the foot of a shaft to the middle of the room, through any wall.
- **A flood that gave up.** The first flood stopped a search after three million points, and called large halls sealed that have a narrow door. Feeling along the walls only is both faster and right.
- **A mouth with a long porch.** One cave seemed sealed because the flood began outside, on the wrong side of a small ridge. It now begins in the whole space in front of a mouth.

## For the game

`lab/patches/10-every-room-reached.patch` holds the rule `cave_room_shut` (in the new file `caves/reach.rs`) and the four cures. The rule costs 1.5 to 2 s for the middle world of the audit and 27 to 39 s for the slowest, on one thread. The caves run side by side, so four threads make it faster. In the game itself it costs nothing. All runs of this experiment used one thread, so equal results on four are expected from the code but not tested.

The rule has no gate over all seeds yet. For the three stored seeds the patch asks for 0, and the seeds 5, 12, 15, 52 and 94 are good tests to add.

What is not covered: a joint or room that rock fills completely, which the rule skips, a room that a wall splits in two, a room that the bear can enter but not leave, and ways that are open but too steep to walk. In 48 worlds, seven places of the plan were full of rock: five joints in dens and two alcoves behind a ledge. They harm nobody.

To repeat: `lab/setup.sh`, then in `lab/` `cargo run --release --bin way_check -- 5,12,15,52,94`. For the caves of today, `lab/setup.sh 03`. The other programs are `cave_ways`, `cave_damage`, `cave_spot` and `cave_plan`.

## Related pages

- [[Lab]]
- [[Caves|Broken Friends/Caves]]
- [[Faults in generated zones|Broken Friends/Faults in generated zones]]
- [[Persistent homology|Background/Persistent homology]]
- [[Procedural caves|Background/Procedural caves]]

## Sources

- The runs of December 27, 2026, on a cloud computer with one thread; `lab/results/e10-cave-ways.txt`, `e10-way-check.txt` and `e11-damage.txt`.
- `rust/worldgen/src/audit/ways.rs`, `caves/build.rs`, `caves/forms.rs`, `caves/field.rs` and `caves/kinds/dig.rs` of the game at commit 4dfe215.
