# Tiles that never line up

**Tiles that never line up** is an experiment on the small patterns in the ground of Broken Friends (December 27, 2026). The salt crust, the sand ripples and the crust of lava are one square picture each, laid side by side. From a hill the squares show. Four slow waves that push the pattern about by up to two meters hide them, for one read of the texture and no more memory. The method that the lab had expected to win, a set of sixteen tiles that fit together at random, lost.

## The question

The tiles are 16 m (salt), 12 m (lava) and 8 m (ripples) wide. The lines of a net have to join, so a cure must not break or blur them. A yes needed four things:

- Seen from above, the ground agrees with a shifted copy of itself at 0.25 or less, for every shift from 6 to 64 m. A repeated tile gives 1.0.
- The contrast of the lines stays within 5 percent.
- No seam shows, close by or far away.
- One read of a texture is enough, with four times the memory or less.

## The candidates

- **Bent coordinates:** the place at which the tile is read moves along waves of 51 to 80 m.
- **Three blended reads:** the ground is cut into triangles, and each corner reads the tile at a random place. The three pictures are blended, each strong near its corner (hex tiling[1]).
- **Corner tiles:** each corner of a grid gets one of two kinds by chance, and there is one tile for each of the 16 ways to place four corners.[2] The points of the net near a corner or a side depend only on the kinds there, so all lines join. The tiles are packed so that they also fit inside the texture, and the usual filtering works.

## Results

The salt crust, measured on 256 by 256 m. *Copy* is how well a piece of 8 m agrees with its best match within 64 m.

| Way | Reads | Memory | Repeat | Copy | Contrast |
|---|---|---|---|---|---|
| Today | 1 | 1 | 1.00 | 1.00 | 1.00 |
| Bent by 1.3 m | 1 | 1 | 0.24 | 0.84 | 1.00 |
| **Bent by 2.2 m** | 1 | 1 | **0.14** | 0.73 | 1.00 |
| Bent by 4.3 m | 1 | 1 | 0.12 | 0.53 | 1.00 |
| Three blended reads | 3 | 1 | 0.05 | 0.48 | 0.94 |
| Corner tiles of 8 m | 1 | 4 | 0.70 | 1.00 | 1.03 |
| Corner tiles of 16 m | 1 | 16 | 0.63 | 0.95 | 0.99 |
| Corner tiles of 8 m, bent by 2.2 m | 1 | 4 | 0.15 | 0.68 | 1.03 |
| No tile, each cell of its own | 0 | 256 | 0.47 | 0.64 | 0.99 |

No way showed a seam in any of the first six mip levels. The step over a seam was 0.014 at most, and steps inside a tile go up to 0.6.

![Above: 120 m of ground today, the same bent by 2.2 m, and 30 m with three blended reads. Below, 30 m each: today, bent by 2.2 m, corner tiles](six-nets.jpg)

The bend of 2.2 m is a yes on all four. It stretches the cells by 14 percent on average and by a third in the worst places, and their area changes between 0.83 and 1.23 times. That makes the salt look more natural, since real cells differ in size too. From 3 m on the cells lean visibly.

## What was learned

- **The eye sees the rows, not the copies.** The honeycomb stands in even rows. Even a net in which every cell is its own agrees with itself at 0.47, and only a bend breaks the rows. That is why the clever tiles lost.
- **Three blended reads win on the numbers and lose close by.** Where two reads meet, the ridges end in the air or cross. They fit sand or grass, not a net.
- **Corner tiles are still right for a pattern with no rows**, or with content that a tile must carry, like paving with a gap here and there.
- The measure of the first plan could not tell rows from copies. The row *no tile* was added when the corner tiles came out worse than expected.

## For the game

The patch is `lab/patches/06-bent-tiles.patch`, 13 lines in `terrain_light.gdshader`. It calculates the bend once for each corner of the terrain mesh and not for each pixel, since the waves are long. It covers the salt, the ripples and the lava. The lab has no Godot, so the shader still has to be compiled and looked at in the game: first a salt pan from a hill, then the dunes, where the ripples now curve a little. For the game as of December 27, 2026, take `lab/patches/today/7-bent-tiles.patch`, as [[Patches for the worlds|Broken Friends/Patches for the worlds]] says.

To repeat the test: `lab/setup.sh`, then in `lab/` `cargo run --release --bin endless_net`, with a folder at the end for pictures.

## Related pages

- [[Lab]]
- [[Aperiodic tilings|Background/Aperiodic tilings]]
- [[Tilemaps and autotiling|Background/Tilemaps and autotiling]]
- [[Stones that lie evenly|Lab/Stones that lie evenly]]

## Sources

- The runs of December 27, 2026; `lab/results/e6-endless-net.txt`.

1. Mikkelsen, Morten S. (2022). ["Practical Real-Time Hex-Tiling"](https://jcgt.org/published/0011/03/05/paper-lowres.pdf). *Journal of Computer Graphics Techniques*. 11 (2): 77–94. The lab used a simple version with random shifts, no turns, and the weights to the power of 7.
2. Lagae, Ares (2007). ["Tile-Based Methods in Computer Graphics"](https://lirias.kuleuven.be/retrieve/67304). Dissertation, Katholieke Universiteit Leuven.
