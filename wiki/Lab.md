# Lab

The **lab** is where the hub tests math for generated worlds and sounds before a project builds on it. Each experiment asks one question, says beforehand which result counts as a yes, and compares the new way with what the project does today. A no is listed as plainly as a yes, so that nobody tries the same idea twice. The code is in the folder `lab/` of the hub's repo, and one command repeats each result.

The times come from a cloud computer (an Intel Xeon at 2.1 GHz). Only the ratio between two ways counts, and it can be another one on a laptop or a phone.

## Worlds and shapes

| Experiment | Question | Answer |
|---|---|---|
| [[Cave walls in a band|Lab/Cave walls in a band]] | Can the caves of Broken Friends be meshed with noise only where a wall is? | **Yes.** The same walls, bit for bit, with the field 2.5 to 6.5 times as fast. The colors and the light got only a tenth faster, not the quarter asked for |
| [[One seed on two systems|Lab/One seed on two systems]] | Does one seed give the same world with another math library? | **No,** and up to 4.8 m apart in one place. A patch makes them equal and moves no old world by more than 0.01 mm |
| [[Rooms that no one can reach|Lab/Rooms that no one can reach]] | Do the caves have ways that are closed though the game's check calls them open? | **Between mouths, no.** But a flood from the mouths found two sealed halls, a sealed den and more in 96 worlds. A patch cures all but a small alcove. Counting loops notices 84% of damage, not the 90% asked for |
| [[Sponge rooms that join themselves|Lab/Sponge rooms that join themselves]] | Does a sponge room need lanes to its middle? | **No.** The pattern closed none of 4,042 known ways, and lanes for the tunnels and to the nearest hole cut a quarter as much. With twice the rock the doors still join, but from the ground the room looks less like a sponge |
| [[Dunes made by the wind|Lab/Dunes made by the wind]] | Are dunes that a wind makes better than dunes from the formula? | **No,** not at 6 to 9 m: they have no steep side and cost four times as much. But the formula's dunes end in blocks. Sand that slides to its angle of rest cures that and keeps 75% of the sand in the middle world, not the 85% asked for |
| [[The camera in tight caves|Lab/The camera in tight caves]] | Does the camera get into rock in narrow tunnels? | **No,** in 0.15 of 1,000 looks, at 50,000 places on the floor of 32 worlds. On walls the game's own alarm is wrong in about 9 of 1,000 looks |
| [[Gullies sixteen at a time|Lab/Gullies sixteen at a time]] | Can the ground of a zone be made faster with the same bits? | **Yes.** The gullies 3.3 to 3.7 times, a plain zone 1.4 to 1.9 times as fast |
| [[Water that finds its way faster|Lab/Water that finds its way faster]] | Can the steps for hollows, lakes and rivers take half the time with the same bits? | **Yes,** nearly. With all patches a plain zone is made 2.3 to 2.7 times as fast as in the game today |
| [[Rivers that made the mountains|Lab/Rivers that made the mountains]] | Can rivers shape the ranges, so that the valleys fit the water? | **Not yet as a replacement.** It takes 0.3 s and has open valleys and gentler ground, but 6 of 20 zones have a fault, against 3 today. Good as a second kind of land |
| [[A way back from each place|Lab/A way back from each place]] | Can the bear leave each place that it can enter? | **No.** 99 of 100 worlds have caves that hold it, 7 in the middle world. With two patches 14 of 349 such places are left in 48 new worlds, and none of 24 stuck great halls |
| [[Rock that fell from the walls|Lab/Rock that fell from the walls]] | Can fallen rock lie at the foot of each wall, within the game's limits? | **Yes,** 4 to 16 times as much as today in 40 of 40 worlds, with the triangles in sight inside the limit. A piece of land takes about twice as long to fill, which is over it |
| [[Ways over the land|Lab/Ways over the land]] | Can the easiest ways between the places of a world be found fast, and can the bear walk them? | **Fast, yes. Walked, no:** each of 40 worlds has places that need a climb. In 14 the bear even starts on a small shelf, and a patch leaves 2 of those |
| [[Plants in rings and bands|Lab/Plants in rings and bands]] | Can plants on dry ground stand in rings and bands, as the game's plan says? | **Yes,** with the same number of plants. The rings cover less ground than hoped |
| [[Counting landforms|Lab/Counting landforms]] | Does a count of ridges, slopes and valleys see a faulty world? | **No,** at most 47% of planted faults. A direct test sees 92% of the steps from rounding, which the game's audit has no rule for |
| [[A shelf of the best seeds|Lab/A shelf of the best seeds]] | Can a cheap score pick worlds that look more varied? | **Yes,** if colors count most: 35 of 40 blind cards, and 6 of 6 blind sheets. It cannot tell which world is better, nor which has a fault |
| [[Stones that lie evenly|Lab/Stones that lie evenly]] | Can rocks and plants be scattered with no clumps and holes by chance, at no cost? | **Yes.** About five times as even with a small table, in the same time |
| [[Tiles that never line up|Lab/Tiles that never line up]] | Can the patterns of salt, sand and lava stop showing squares? | **Yes,** with a slow bend and still one read. Sets of tiles that fit at random lost |

## Sound and motion

| Experiment | Question | Answer |
|---|---|---|
| [[Echo filters for the reverb|Lab/Echo filters for the reverb]] | Can the reverb of Ballad Falls get dense echoes for almost no work? | **Yes,** with four short allpass filters and 2% more work in the mix. But it is closed: Ballad Falls had tried this on December 6, and Mikey chose the reverb without it. The planned table of 36 numbers failed |
| [[Tunes that end at home|Lab/Tunes that end at home]] | Can every tune end on the home note without changing the rest? | **Yes.** From 80.5% to 100% as written, by moving one note |
| [[Endings that are heard|Lab/Endings that are heard]] | Can the last note that sounds be the home note, whatever the layers do? | **Nearly.** From 67% to 91.5%, with no other layer changed. The goal was 93% |
| [[Tunes that fit their chords|Lab/Tunes that fit their chords]] | Can tunes obey exact rules and stay what they are? | **Not by the exact method,** which loses the repeats. Bars that move whole cut the notes that rub from 11 in 100 to under 1 and keep every repeat |
| [[A second voice under the tune|Lab/A second voice under the tune]] | Can a second voice be planned for the whole tune? | **Yes.** No rubs, against 12 in 100 for the fixed third of today, for almost no time |
| [[All the winners at once|Lab/All the winners at once]] | Do the changes to the music undo each other? | **No.** With a last chord that lets the tune come home, 93% of the tunes end there, not 67%, and nearly no note rubs. [[Six patches|Ballad Falls/Patches for the music]] are ready, one for each yes or no |
| [[A tune that grows|Lab/A tune that grows]] | Can the tune of a long piece change by small steps and come home? | **Yes, on paper.** The longest time on the same bars falls from 192 s to 81 s in pieces of about ten minutes. The sections of long pieces take 1.2 times as long to make, inside the limit now. It waits for Mikey's ears |
| [[An exam from Mikey's ears|Lab/An exam from Mikey's ears]] | Does any measure agree with what Mikey heard in his old albums? | **Yes, two.** 88% of the pairs in his order, against 67% for the measure used until now. Only 14 loops, so new guesses wait for his ears |
| [[Chords that stay near|Lab/Chords that stay near]] | Do the chords move less in their nearest inversions? | **A little.** 15% less in plain loops, not the 30% claimed before |
| [[Leaves that flutter|Lab/Leaves that flutter]] | Can the leaves of Bent Fables fall like real ones at no more than three times the keys? | **Not quite.** They look like leaves, but need four times the keys |
| [[Landings on the beat|Lab/Landings on the beat]] | Do more landings fall on the beat if starts count less? | **No.** The rule of today is as good on 364 scenes |
| [[Cameras that glide|Lab/Cameras that glide]] | Do the cameras of Bent Fables change speed in a jerk? | **Seldom.** 17% of the scenes, and the cure did not work |
| [[Steps on six grounds|Lab/Steps on six grounds]] | Can code make the sound of a step on each ground, with no files? | **Yes, on paper.** A judge names 99.8% of the steps and no two are alike. Snow and water cost a little more than allowed, and nobody has heard them |
| [[Losing a limb without a jump|Lab/Losing a limb without a jump]] | Can the bear change its gait without an arm that jumps? | **Yes.** From 151° to 45° in a step at worst, at no cost, by a cure at the source and not by the planned fade |

## How the bear could move

| Experiment | Question | Answer |
|---|---|---|
| [[One walk for many bodies|Lab/One walk for many bodies]] | Does today's walk carry friends of other sizes? | **Whole, yes,** all 500 of them. On one leg, 45% fail, and two small changes to the hop repair every one |
| [[A paw that stays on the ground|Lab/A paw that stays on the ground]] | Why does the crawling bear's paw sink into the floor? | **The arm may not get short enough,** and a lying bear leans too little on a slope. Both cured: 0 mm on a floor and on slopes up to 30 degrees at the normal speed |
| [[Hills that matter to the walk|Lab/Hills that matter to the walk]] | Does the land matter more if slopes and speed have a say? | **On steep land, yes.** A bear that sits and slides over an edge tumbles 0.04 times in a walk, not 0.56. On gentle ground no new way opens |
| [[Stiff legs on real ground|Lab/Stiff legs on real ground]] | Would knees put the feet on the ground better? | **No.** The legs are too short on a slope, not too long. A lower body cures most of it |
| [[A bear moved by physics|Lab/A bear moved by physics]] | Could physics move the bear all the time? | **It can, but should not.** The limbs stop mattering and the feet slide. Rolling out of a tumble after 0.3 s is worth it |
| [[A rope with a spike|Lab/A rope with a spike]] | What can a spike hook, and how to simulate the rope? | **8 m is enough in caves.** One exact distance with bends beats every chain, and the air must stop eating the speed |

## Rules of the lab

- The question and the result that counts as a yes are written in `lab/questions.md` before the first run.
- The baseline is the code that the project uses today, at a fixed commit, not a straw man.
- Two runs, and runs with one and with four threads, must give the same bits.
- What was measured, what a source says and what is only likely are kept apart in the text.
- A change that a project could use lies in the hub's repo as a patch: for worlds in `lab/patches/` ([[Patches for the worlds|Broken Friends/Patches for the worlds]]), for the music in `lab/sound/ready/` ([[Patches for the music|Ballad Falls/Patches for the music]]), and for the bear in `lab/motion/limbs/ready/` ([[Patches for the bear|Broken Friends/Patches for the bear]]). The lab does not change the projects' own repos.

## Related pages

- [[Approaches to movement|Broken Friends/Approaches to movement]]
- [[Findings for the game's sessions|Broken Friends/Findings for the game's sessions]]
- [[New methods for the generator|Broken Friends/New methods for the generator]]
- [[Experiments|Ballad Falls/Experiments]]: the lab tests that Ballad Falls ran in its own repo.
- [[Expert guide to procedural generation|Hub/Expert guide to procedural generation]]
