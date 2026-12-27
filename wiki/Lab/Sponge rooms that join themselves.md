# Sponge rooms that join themselves

**Sponge rooms that join themselves** is an experiment on the caves of Broken Friends (December 27, 2026). Some large rooms of the game are filled with a sponge of rock, and the game cuts a lane through it for every tunnel. The experiment asked whether the ways that the pattern already has are enough. They are: no known way was closed by the pattern in 26 rooms. Short lanes to the nearest hole do the same work with about a quarter of the cutting, and a sponge without any pattern can be made to join every door too.

## The question

The sponge is a [[gyroid|Background/Gyroids]] or, in some rooms, a mix with Schwarz P. Both have a net of round rooms with straight ways between them, at places that can be written down. `forms.rs` does not use the net. It opens a lane of 4 m radius from each door to the middle and a clear place there, because "without this it closed them".

Three things were tested, each with a yes that was fixed beforehand:

- **A, the known ways:** 99 of 100 of them are open for a ball of 1 m radius, in the real rooms with their bend and their rough walls.
- **B, short lanes:** each door gets one lane to the nearest room of the net. All doors stay joined for the same ball, and less than half as much rock is cut.
- **C, no pattern:** a sponge from smooth noise joins all doors in 100 of 100 rooms, for at most twice the time of the pattern.

## How it works

The places of the net are known in the straight pattern, but the game bends the pattern with two slow noises and stretches it. The new function `place_of` goes back through the bend: guess the place, look how far the bend moves it, correct, and repeat twelve times.

For C, the level at which rock begins is not chosen but found. All cells of the room are sorted from the most open to the most solid and joined one after another with union-find ([[Percolation in random fields|Background/Percolation in random fields]]). The value at which the last door joins the others is the most rock that this room can hold. A margin of 1 m is added for the ball.

## Results

The chance of a sponge room was set to 1 for 96 seeded worlds. 26 worlds had a cave with space for one, with 1 to 7 doors, 90 in all.

**A: yes.** 4,030 of 4,042 ways were open for the ball. The other 12 are in one room, and there another rock stood in the way, not the sponge.

**B: yes.**

| What is kept open | Doors joined for a ball of 1 m, of 90 | Rock cut from the pattern | Closed tunnels, by the game's check |
|---|---|---|---|
| Today: lanes to the middle, and the tunnels | 90 | 4.4 percent | 1 |
| A short lane to the nearest hole, and the tunnels | 90 | 1.2 percent | 1 |
| Only the tunnels | 88 | 1.1 percent | 1 |
| Nothing | 86 | 0 | 28 |

So the old remark was right about the tunnels that pass through a sponge at its rim, and too careful about the middle of the room. On foot, with steps of at most 45 degrees, 76 doors were joined with the lanes of today and 78 with the short ones. The one closed tunnel was closed by other rock, see [[Rooms that no one can reach|Lab/Rooms that no one can reach]].

**C: yes.** Noise joined every door in 156 of 156 rooms, the 26 real shapes with six seeds each. Its values took 0.63 times as long as those of the pattern, and 1.7 times with the search for the level.

## What it could look like

The surprise is how empty the rooms of today are. The pattern fills 22 percent of a room with rock, in the middle of 156 tries, and a bear at the floor sees a hall with pillars. The same rooms could hold about 70 percent and still join every door, with the pattern or with noise.

![Cuts through two rooms 2 m over the floor: dots of rock today, a net of holes at the most rock of the pattern, winding ways at the most rock of the noise](sponge-floors.jpg)

- **Pattern:** at the most rock the holes stand in rows, and a player learns the rows.
- **Noise:** ways wind, widen and end, which is what people call a cave. The room differs from every other.
- **Mixed patterns are fragile.** With half to three quarters of Schwarz P in the mix, some rooms could hold only 11 to 25 percent, because the holes of the two patterns do not lie at the same places.

A level halfway between today and the most would give a real sponge with room to spare. Nobody has seen one in the game yet.

## For the game

`lab/patches/11-sponge-rooms.patch` adds the net (`rooms`, `place_of`) and a setting, `sponge_ways`. It stays at the lanes of today until someone sets it to `Rooms`. The first use may not be the lanes at all: the net gives a place for each light, each prop and each number in the audit.

The noise sponge is only in the lab, in `lab/src/bin/sponge_random.rs`. To repeat: `lab/setup.sh`, then in `lab/` `cargo run --release --bin sponge_ways -- 7,34` and `--bin sponge_random -- results/e12-sponge-ways.txt`.

## Related pages

- [[Lab]]
- [[Gyroids|Background/Gyroids]]
- [[Percolation in random fields|Background/Percolation in random fields]]
- [[Procedural caves|Background/Procedural caves]]
- [[New methods for the generator|Broken Friends/New methods for the generator]]

## Sources

- The runs of December 27, 2026, on a cloud computer with one thread; `lab/results/e12-sponge-ways.txt` and `e12-sponge-random.txt`.
- `rust/worldgen/src/caves/forms.rs` of the game at commit 4dfe215.
