# Counting landforms

**Counting landforms** is an experiment on Broken Friends (December 28, 2026). Ten numbers say which part of a land is ridge, spur, slope, hollow, valley and so on. The hope was that a bad world would show in these numbers, so that the generator's audit could find faults that nobody wrote a rule for. They do tell the 25 kinds of land apart better than what the game has now, but they miss most planted faults, so the answer is no. A direct test for each fault sees far more, and three of those faults have no rule in the audit today. The best of them, for stairs in the ground, then went over 220 real worlds and found nothing wrong where the bear walks.

## The question

In the first test the numbers told eroded land from plain noise ([[New methods for the generator|Broken Friends/New methods for the generator]]). The audit of the game has 62 rules, each for a fault that somebody saw first. A general measure could see the next one before Mikey does. The yes was fixed beforehand: at least 90 percent of planted faults seen, with at most 5 percent false alarms, and at least one kind of fault that the audit lets through.

## How it works

**The count.** For each place on a grid of 2 m, the program looks in eight directions and notes whether the ground there rises over or falls under the level. The pattern of the eight answers is one of ten [[landforms|Background/Measuring terrain realism]]. It is done twice, with a look-out of 8 m and of 32 m, and gives 20 numbers for each tile of 128 m.

**The planted faults.** Each fault goes into a disc of 200 m, a tenth of the ground of the bear:

- **Steps:** the height is rounded to 2 m.
- **Teeth:** one sample in 33 stands 1.5 m higher.
- **Smooth:** each sample is the mean of 17 by 17 samples.
- **A seam:** one side of a line stands 2 m higher.
- **A lattice:** a bump of 0.5 m on a grid of 8 m.

**The alarm.** A tile is odd if no tile of another good world is like it. A world raises the alarm if its eight oddest tiles together are odder than those of 95 percent of the good worlds.

**A second, direct way.** After the first results the lab also wrote one small test for each fault, on the full 1 m of the ground. The one for the lattice folds the ground: all samples with the same place in a period of 4 to 16 m go into one mean, so the land cancels out and only a lattice stays. Astronomers find pulsars in this way.

## Results

111 good worlds and 36 worlds with each fault planted. The count sets its alarm so that 5 percent of the good worlds raise it, and each direct test so that 2 percent do.

| Fault | Seen by the count | Seen by its direct test | Rule in today's audit |
|---|---|---|---|
| Steps of 2 m | 47% | **92%** | none |
| Teeth of 1.5 m | 11% | **80%** | from 3 m on |
| Smooth ground | 28% | 25% | none |
| A seam of 2 m | 11% | 2% | from 15 m on |
| A lattice of 0.5 m | 8% | 25% | none |

**No.** The yes was 90 percent, and the best is 47. The reason is the variety that the game got in December: its 25 kinds of land differ more from each other than a good world differs from the same world with a fault. With its own clean world beside it, 92 of 100 worlds with steps look odder, but the audit never has that pair.

**The direct tests** ran on 70 good worlds and 40 for each fault, and take 20 to 36 ms for a world. Only the one for steps passes the limit of 90 percent. Together, the five give a false alarm in 11 percent of the good worlds. That is too much for a gate that stops a change, and fine for a list to look at.

**The seam** is lost in a land full of cliffs of 2 m. It has to be found in the code, by comparing the two sides of each border, and not in the picture of a finished world.

## Stairs in real worlds

The direct test for steps had only seen steps that the lab planted. So a sharper one looked for stairs that nobody planted: three or more level treads with risers of the same height, within 30 m, along a row or a column of the ground. It went over 200 seeded worlds and 20 plain ones.

| Stairs in the ground | Result | Yes if |
|---|---|---|
| Worlds with an unwanted stair of 0.1 ha or more where the bear walks | **0 of 220** | a fault from 3 in 100 on |
| Largest stair of all, on the floor of a lake | 0.16 ha | |
| Planted stairs that the test sees, in 40 worlds that it did not know | **39 of 40** | 9 of 10 |
| False alarms in the same 40 worlds | **none** | up to 2 in 100 |
| Time for a world | 55 to 122 ms, mostly 75 | up to 50 ms |

**There is nothing to repair.** The generator makes no stairs on dry ground. What is left lies under water, and the pictures show why: a step fills each hollow up to its rim, and the borders between two filled hollows stay on the floor of the lake. The test is ready as a rule for the audit, on dry ground only. It takes longer than planned, which a check of a few worlds can bear.

**Cracks like a plowed field.** Some bare limestone in world 311 has cracks in rows, as if somebody had plowed it. A first count said that 8 of its 140 tiles of rock have such rows. With cracks of uneven width and length the rows there were gone. But 40 of the first 80 worlds have beds of rock that show, and only 14 of their 4,801 tiles have rows today, in 11 worlds. With the change it was 15. So the fault is rare, the change does not help in general, and the lab dropped it.

## The river mountains

**The river mountains** of [[Rivers that made the mountains|Lab/Rivers that made the mountains]] did not go through this. Their faults are in the water, such as a buried fall or a dry lake mouth, and both ways read only the ground.

## For the game

- **As a rule of the audit:** the tests for steps and teeth in `lab/land/src/bin/grain.rs` are worth taking over. The sharper test for stairs is `lab/land/src/bin/stairs.rs`: a square of 32 m on dry ground with a third of it in stairs is an alarm, and none of 220 worlds has one. The one for teeth needs its limit from more worlds. The numbers of the count are not worth it.
- **For the finder of places:** the 20 numbers tell the 25 kinds of land apart better than the seven numbers for the bare ground in `measure.rs` do (51 against 31 percent right, where chance gives 8, and 61 with both together). `measure.rs` serves the search for a place that looks like a photo, and the count could help there. It takes 0.3 s for a world on one thread.

To repeat: `lab/land/setup.sh`, then in `lab/land/` `cargo run --release --bin forms -- clean.f32 401-460`, `--bin forms -- faults.f32 561-600 faults`, `python3 forms.py clean.f32 faults.f32` and `--bin grain -- 561-600 faults`. The stairs: `--bin stairs -- 1-200` and `--bin stairs -- 301-340 faults`. The rows: `--bin rows -- 1-80`.

## Related pages

- [[Lab]]
- [[Measuring terrain realism|Background/Measuring terrain realism]]
- [[Rivers that made the mountains|Lab/Rivers that made the mountains]]
- [[New methods for the generator|Broken Friends/New methods for the generator]]

## Sources

- The runs of December 27, 2026, on a cloud computer; `lab/results/e32-landforms.txt`, `e37-stairs.txt` and `e38-rows.txt`.
- `rust/worldgen/src/audit/mod.rs` and `measure.rs` in the game repo `nowmichaelclark/brokenfriends` at commit d218014.
