# Counting landforms

**Counting landforms** is an experiment on Broken Friends (December 28, 2026). Ten numbers say which part of a land is ridge, spur, slope, hollow, valley and so on. The hope was that a bad world would show in these numbers, so that the generator's audit could find faults that nobody wrote a rule for. @LEAD@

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

@TABLE@

@TEXT@

## For the game

- **As a rule of the audit:** @RULES@
- **For the finder of places:** the 20 numbers tell the 25 kinds of land apart better than the seven numbers for the bare ground in `measure.rs` do (@KIND@). `measure.rs` serves the search for a place that looks like a photo, and the count could help there. It takes 0.3 s for a world on one thread.

To repeat: `lab/land/setup.sh`, then in `lab/land/` `cargo run --release --bin forms -- clean.f32 401-460`, `--bin forms -- faults.f32 561-600 faults`, `python3 forms.py clean.f32 faults.f32` and `--bin grain -- 561-600 faults`.

## Related pages

- [[Lab]]
- [[Measuring terrain realism|Background/Measuring terrain realism]]
- [[Rivers that made the mountains|Lab/Rivers that made the mountains]]
- [[New methods for the generator|Broken Friends/New methods for the generator]]

## Sources

- The runs of December 27, 2026, on a cloud computer; `lab/results/e32-landforms.txt`.
- `rust/worldgen/src/audit/mod.rs` and `measure.rs` in the game repo `nowmichaelclark/brokenfriends` at commit d218014.
