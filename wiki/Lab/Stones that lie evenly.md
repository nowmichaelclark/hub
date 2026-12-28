# Stones that lie evenly

**Stones that lie evenly** is an experiment on how Broken Friends scatters its rocks, pebbles and shrubs (December 27, 2026). Chance leaves clumps and bald patches that nobody asked for. A small table of ranks in place of the random number makes the scatter about five times as even, and it takes no more time.

## The question

Each stone of the game has its own cell in a grid. A random number for the cell decides whether the stone exists. The cells are even, but the choice of the cells is not: some neighbors all get a stone and other places get none. The clumps lie on top of those that the generator wants, near a cliff or in a hollow, and blur them.

A yes needed three things, for shares of 10 to 50 percent of the cells:

- The number of stones in a window that holds 10 on average varies half as much, or less.
- The largest empty circle is a quarter smaller, or more.
- A chunk takes no more time than today.

## How it works

The table has 64 by 64 cells, each with a rank from 0 to 4,095. A tenth of the cells is taken by chance and moved about until it lies evenly. Then each next cell is the one in the middle of the largest hole that is left. This is the void-and-cluster method, which Robert Ulichney described for the dots of printed pictures.[1] A cell gets its stone if its rank, as a part of the whole, is under the chance at that place. So any share of the cells is spread evenly, and a chance that changes over the ground still works. The seed moves, turns and mirrors the table, so two worlds do not look alike.

## Results

Eight seeds, middle value. The first number is the variance of the count in a window divided by its mean: 1 is pure chance, 0 is a perfect grid. The hole is the largest empty circle, in mean distances between stones.

| Share of the cells | Random: count | Ranks: count | Random: hole | Ranks: hole |
|---|---|---|---|---|
| 10 percent | 0.90 | 0.14 | 1.75 | 0.90 |
| 20 percent | 0.81 | 0.14 | 1.79 | 0.98 |
| 35 percent | 0.69 | 0.16 | 1.73 | 1.08 |
| 50 percent | 0.56 | 0.18 | 1.71 | 1.13 |

True Poisson disks, the best known scatter for the eye, reach 0.15 and 0.87. But they need a search over the whole ground, and the table does not.

In real zones of the game (seeds 1, 7 and 42) a rock had 0.6 to 0.8 near neighbors by chance and 0.1 to 0.3 with the ranks. The pebbles changed less, because the generator wants them in heaps. The time of all chunks was the same: 49 to 56 ms for the pebbles both ways. The table is made once, in about 30 ms.

All three answers are yes.

![Three scatters with one stone in ten cells: by chance on the left, by the formula R2 in the middle, by the table of ranks on the right](three-ways.jpg)

## What was learned

- **A formula with no table is as even by the numbers but not to the eye.** The sequence R2 needs only two multiplications ([[Blue noise and hyperuniformity|Background/Blue noise and hyperuniformity]]). Its stones stand in slanting rows, which the numbers do not show and the picture does.
- **The first measure was wrong.** It looked for the largest hole within a fixed distance, so big holes were cut off and chance looked better than it is. The Poisson disks, whose answer is known, showed the mistake.
- **More freedom in the cell** (a stone may leave the middle of its cell only half as far) helps a little at small shares and does harm above a third.

## For the game

The patch is `lab/patches/05-even-ranks.patch`. It adds `ranks.rs` and one setting, `even_ranks` in `ScatterParams`, which is off. With it off every world stays as it is. For the game as of December 27, 2026, take `lab/patches/today/8-even-ranks.patch`, as [[Patches for the worlds|Broken Friends/Patches for the worlds]] says.

The table repeats after 64 cells. That is 320 m for the rocks and 58 m for the pebbles. The chance changes over the ground, so the repeat should not show, but only a look from a high place can tell. Whether the even scatter looks better is a matter for Mikey's eye. The same table can also share out cells to several kinds of plants, as [[New methods for the generator|Broken Friends/New methods for the generator]] describes.

To repeat it: `lab/setup.sh`, then in `lab/` `cargo run --release --bin even_stones` and `--bin even_scatter`.

## Related pages

- [[Lab]]
- [[Blue noise and hyperuniformity|Background/Blue noise and hyperuniformity]]
- [[Noise for terrain and placement|Background/Noise for terrain and placement]]
- [[Tiles that never line up|Lab/Tiles that never line up]]

## Sources

- The runs of December 27, 2026; `lab/results/e5-even-stones.txt`.

1. Ulichney, Robert (1993). ["The void-and-cluster method for dither array generation"](https://staging--surmblog.netlify.app/things/ditherpunk/bluenoise-1993.pdf). *Proceedings of SPIE*. 1913: 332–343.
