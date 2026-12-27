# Lab

The **lab** is where the hub tests math for generated worlds and sounds before a project builds on it. Each experiment asks one question, says beforehand which result counts as a yes, and compares the new way with what the project does today. A no is listed as plainly as a yes, so that nobody tries the same idea twice. The code is in the folder `lab/` of the hub's repo, and one command repeats each result.

The times come from a cloud computer (an Intel Xeon at 2.1 GHz). Only the ratio between two ways counts, and it can be another one on a laptop or a phone.

## Worlds and shapes

| Experiment | Question | Answer |
|---|---|---|
| [[Cave walls in a band|Lab/Cave walls in a band]] | Can the caves of Broken Friends be meshed with noise only where a wall is? | **Yes.** The same walls, bit for bit, with the field 2.5 to 6.5 times as fast |
| [[One seed on two systems|Lab/One seed on two systems]] | Does one seed give the same world with another math library? | **No,** and up to 4.8 m apart in one place. A patch makes them equal and moves no old world by more than 0.01 mm |
| [[Gullies sixteen at a time|Lab/Gullies sixteen at a time]] | Can the ground of a zone be made faster with the same bits? | **Yes.** The gullies 3.3 to 3.7 times, a plain zone 1.4 to 1.9 times as fast |

## Sound and motion

None yet.

## Rules of the lab

- The question and the result that counts as a yes are written in `lab/questions.md` before the first run.
- The baseline is the code that the project uses today, at a fixed commit, not a straw man.
- Two runs, and runs with one and with four threads, must give the same bits.
- What was measured, what a source says and what is only likely are kept apart in the text.
- A change that a project could use lies in `lab/patches/` as a patch. The lab does not change the projects' own repos.

## Related pages

- [[Findings for the game's sessions|Broken Friends/Findings for the game's sessions]]
- [[New methods for the generator|Broken Friends/New methods for the generator]]
- [[Experiments|Ballad Falls/Experiments]]: the lab tests that Ballad Falls ran in its own repo.
- [[Expert guide to procedural generation|Hub/Expert guide to procedural generation]]
