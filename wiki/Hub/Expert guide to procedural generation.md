# Expert guide to procedural generation

**This guide** is for a session that is about to design, change or judge a generator in Broken Friends, Ballad Falls or Bent Fables. It says which questions to ask first, how to pick a method, what experts know that beginners do not, which mistakes come back and how to see them, and how to tell whether the result is good. It rests on the sourced pages in `wiki/Background/`, on the findings in the project folders, and on small tests of December 27, 2026, which are marked "tested here". The names in the links are the pages to open next.

The shortest form of the guide:

1. Say what must always hold, what should vary, and who would notice.
2. Let structure come first and detail last. Compute the thing that must not break, and never hope for it.
3. Make each random choice a function of the seed and its own name or place.
4. Push a few traits far. Do not wiggle all of them.
5. Look at hundreds of results at once, and measure before and after.

## Ask these first

Write the answers down before any code. Most bad generators come from a skipped question and not from a bad algorithm.

- **What must hold in every result?** For example: each cave has a way out, a tune ends on the home note, a scene never shows an empty frame. These lines become constraints or repairs, and later the tests.
- **What should a person feel as different?** Name three to seven traits in plain words, such as steep, wet, dense, calm. They become dials.
- **Who depends on it?** Later steps, saved games, shared seeds and stored fingerprints all break when a draw or an order changes.
- **When does it run?** While a player waits, in the background, or once on a computer before release. A slow method is fine in the last case, since its result ships as data.
- **Whole or local?** A place in an endless world must be computed from what is near it. A closed zone of fixed size may use steps that see everything, such as drainage.
- **Must it be the same on each machine?** If so, the list of allowed maths is short ([[Floating-point determinism|Background/Floating-point determinism]]).
- **How will it be judged, and by whom?** If no number and no person is named, the work has no end.

## Pick the method by what must hold

Start at the top and take the first row that fits. A row further down costs more.

| What the result needs | Method | Cost | Breaks when | Open next |
|---|---|---|---|---|
| Natural detail with no meaning | Noise, warped or layered | Very small for each point | It has to make large structure or connect things | [[Noise for terrain and placement|Background/Noise for terrain and placement]] |
| Good parts in new combinations | Hand-made parts and weighted choice | Almost none | The parts are recognized | [[Seeded variety that stays good|Background/Seeded variety that stays good]] |
| Structure inside structure | Grammar or rewriting rules | Small | Rules must know about far places | [[Grammars and rewriting|Background/Grammars and rewriting]] |
| Shapes that a process made | Simulation or its formula | Seconds a zone | Steps are too large, or the edge has no rule | [[Landscape evolution solvers|Background/Landscape evolution solvers]] |
| A look learned from one example | [[Wave function collapse|Background/Wave function collapse]] in blocks | Seconds to minutes for 100 by 100 cells in one study | Something must hold across the whole map | [[Constraint-based generation|Background/Constraint-based generation]] |
| A rule about the whole, proved | Solver: SAT or answer sets | A quarter second to minutes, hard to predict | The map is large, or values are not whole steps | [[Constraint-based generation|Background/Constraint-based generation]] |
| A puzzle that can be solved | Play backward from the solved state; try all small changes | Seconds to minutes | It has a shortcut that nobody looked for | [[Generated puzzles|Background/Generated puzzles]] |
| Fair or likely picks among valid ones | Exact counting, or a random walk with a score | Small if exact; long and uncertain for a walk | The walk is stopped by a clock | [[Sampling in procedural generation|Background/Sampling in procedural generation]] |
| Many good results that differ | Quality diversity search before release | Minutes to days | The features do not match what people notice | [[Quality diversity search|Background/Quality diversity search]] |
| Settings that one person likes | Show four, ask for the best, let the answers choose the next four | About 5 to 20 rounds for up to a dozen settings, in small studies and simulations | The settings do not change by degrees, or there are too many | [[Learning taste from choices|Background/Learning taste from choices]] |
| Better generator code | Language model that edits code against a scorer | About 25 dollars a run in one study | The score misses what matters | [[Programs that write generators|Background/Programs that write generators]] |
| A texture that grows and heals | Tiny neural or logic automaton | Training on a graphics card, cheap to run | It needs facts from far away | [[Neural cellular automata|Background/Neural cellular automata]] |
| Style from many examples | Trained model | A graphics card, often in play too | Data is scarce, or bits must agree | [[Machine learning for game levels|Background/Machine learning for game levels]] |

Strong generators mix rows. A common good order is a planner for the whole (graph, solver or grammar), a process for the form (simulation), noise for the skin, and parts by hand at the few places that people remember.

## What experts do differently

**They guarantee, then decorate.** The way through a level comes first and the walls grow around it. Spelunky works like this ([[Zone recipe|Broken Friends/Zone recipe]]). A check at the end with a new try is the second choice, since it hides how often the first try fails. If more than a few tries in a hundred fail, the method is wrong for the rule.

**They look for the exact threshold.** Many wishes have one number at which they come true. The caves of [[New methods for the generator|Broken Friends/New methods for the generator]] show it: sort the cells by value, join neighbors with union-find, and the level at which two mouths connect falls out, with no trial and error. The same trick finds the lowest pass between two valleys, or the largest stone that still leaves a path.

**They ask what need not be computed.** Before a loop is made faster, look at which of its results are read. The mesh of a cave needs exact values only beside a wall, and elsewhere only the sign. Bounds that need no noise settle most of the points, so the same walls, bit for bit, took 2.5 to 6.5 times less time in the lab ([[Cave walls in a band|Lab/Cave walls in a band]]). Shortcuts by a rule of thumb changed the walls there, and only a rule with a proof kept them.

**They ask whether the order matters.** Much slow code works in a strict order that the result does not need. The search for hollows in Broken Friends sent a million cells through one ordered queue. The answer for a cell on a slope is fixed whatever the order, so only the rims between hollows need the queue, and the search takes a quarter of the time with the same bits ([[Water that finds its way faster|Lab/Water that finds its way faster]]).

**They move the seed's work to the front.** All chance is drawn before a search or a solver starts, and what follows is fixed ([[Constraint-based generation|Background/Constraint-based generation]]). The result can then be repeated and explained.

**They turn global rules into local ones.** Tiles whose edges are decided by random bits at the grid corners always fit, with no search. Coloring a grid so that neighbors differ is a nearly local job with four colors and needs the whole grid with three, at least for methods without random choices ([[Constraint-based generation|Background/Constraint-based generation]]). When a rule cannot be met locally, one more tile or color can cure it. To join all places with exactly one way between any two is proved to have no local method on a network that is not known ahead, such as a grid with random cells blocked. On a full grid it has one: each cell opens to the east or to the south by its hash. The price is a slant that shows. Without the slant, let the maze have loops, or plan it block by block ([[Generation in any order|Background/Generation in any order]]).

**They count knowledge, not results.** More random parts raise the number of results for free and add nothing to look at. In a formal model, the richest result can hold no more than the count of results and the length of the code allow together ([[Measuring variety|Background/Measuring variety]]). Beyond more random detail, richness has to come from more rules. So the useful question is which rule about the real thing is still missing.

**They test the score before they trust it.** A score of how different two worlds are seems easy: add up the differences of all traits. In the lab, such a sum agreed with a blind look in 63 of 100 sets of three worlds, where a coin gets 50. Colors had to count most. With the weights taken from the first 60 sets, it agreed in 35 of 40 new ones ([[A shelf of the best seeds|Lab/A shelf of the best seeds]]). Fit on one set, test on another, and write the answers down before you read the score.

**They steal from nature with numbers.** [[River network laws|Background/River network laws]] and [[Landscape types and their sizes|Background/Landscape types and their sizes]] give exponents and spacings that a result can be held against. Music has the same in [[Measuring generated music|Background/Measuring generated music]].

## Rules for seeds

- **Draw by name or by place.** `hash(seed, "water.pond_part")` or `hash(seed, x, z, "stone")` gives a value that no other change can move. A shared counter lets one new draw change everything after it.
- **Never let the order decide.** The result must not change when chunks are made in another order or on other threads. Sort before you loop, and break each tie by a fixed rule.
- **Stop by count and not by time.** A search that ends after 50 milliseconds gives another world on a slow laptop.
- **Whole numbers where a branch hangs on it.** A tiny difference in a decimal number is harmless in a height and not in a comparison. In the lab, two math libraries gave the same worlds to within a millimeter nearly everywhere, and 4.8 m apart at one place where the difference tipped a choice ([[One seed on two systems|Lab/One seed on two systems]]).
- **Keep old seeds or say that they end.** Store a version with the seed. Fingerprints of a few plain worlds show which part moved.

### Even spacing with no order

Bridson's method for evenly spaced points depends on the order in which it runs, so two chunks do not agree at their border. This one does not. Give each candidate point a hash as its rank.

```text
round 1: keep a point if no candidate within r has a lower hash
         drop each point within r of a kept one
round 2: the same again, among those not yet decided
```

A point needs candidates only from within r after one round, 3r after two and 5r after three, so a chunk with that much margin always agrees with its neighbor. In 60 small tests no point differed at that margin. With a margin of only half of `r`, about 30% of the points differed with two or three rounds. Tested here with 20 candidates for each square of side r: one round gave 0.32 points for each such square, two gave 0.50, three 0.60 and four 0.62. After four rounds about five of 32,000 candidates were still open, and after five none. One round fits scattered stones, and two or three fit a dense field. The same rounds pick any set of things of which no two may be neighbors, such as camps, landmarks or special tiles. Run until nothing is open, the result equals that of one pass through all of them in the order of their hashes, which is a proved statement ([[Generation in any order|Background/Generation in any order]]). Stopped earlier, it is a part of that result.

Where things already sit on a grid of cells, a stored tile of ranks does the same job for one lookup in each cell. For any share of cells, the kept ones are evenly spread, and the number in a zone hardly changes ([[New methods for the generator|Broken Friends/New methods for the generator]]).

## Why everything looks the same

This is the most common fault, and it follows from arithmetic. If each knob is drawn on its own, the sums that a person feels all end near the middle. Tested here with 4,000 made-up zones of 40 knobs from -1 to 1, where a trait is the average of the six or seven knobs that belong to it:

| | Independent knobs | One or two heroes |
|---|---|---|
| Spread of the distance between two zones | 9% of the average | 26% of the average |
| Strongest trait of a zone, on average | 0.37 | 0.82 |
| Zones with a trait above 0.6 | 3% | 98% |

With independent knobs, all pairs of zones are about equally different, so none stands out, and more knobs make it worse (7% at 80 knobs). The heroes of the [[Zone recipe|Broken Friends/Zone recipe]] are the right cure. The lesson for a new knob is that it belongs to a dial, and that a knob that moves alone adds cost and little variety.

Three more cures:

- **Vary the kind and not only the amount.** Two worlds with another process, such as dunes against karst, differ more than two sizes of hill.
- **Vary the spacing.** The distance between valleys, stones or beats sets the character more than their height does.
- **Remove before you add.** Leave a trait out in some results. A world with no water makes the next lake matter.

## Mistakes and how to see them

| What you see | Usual cause | Cure |
|---|---|---|
| Every result is nice and none is remembered | Independent knobs; no landmark | Heroes, and one hand-made or extreme thing in each |
| Straight lines, a grid or diagonals show through | Noise along the axes, D8 flow on flat ground, cells as shapes | Turn or warp the noise, random tie weights, contour a smooth field |
| Squares of a repeated picture show from far away | Each tile lies just as its neighbor does | Bend the coordinates by a tenth of a tile or more with long waves; sets of tiles that fit at random did worse in the lab ([[Tiles that never line up|Lab/Tiles that never line up]]) |
| Seams between chunks | The result depends on the order or lacks a margin | Rules by place, margin as wide as the rule reaches |
| Thin walls or tunnels vanish | Shape finer than the grid | A radius of at least 0.9 cells ([[Lipschitz bounds for distance fields|Background/Lipschitz bounds for distance fields]]), or its own mesh |
| Two parts disagree at an edge | Two sources for one thing | One is the source and the other reads it ([[Faults in generated zones|Broken Friends/Faults in generated zones]]) |
| A repair breaks another place | A late step changes what an early one read | Repair at the source, then look at many seeds |
| A player is stuck though a path exists | A place with a way in and none out | Test that each reachable place also has a way back. In Broken Friends 99 of 100 worlds had such caves ([[A way back from each place|Lab/A way back from each place]]) |
| A repair passes the check and fails in play | The check and the player do not move alike | Let the real movement code try the repaired places |
| The average is right and single results are odd | Only averages were measured | Look at the worst ten and not at the mean |
| A small change moved all worlds | A shared counter of random numbers | Named draws |
| It works on the seeds in use | Tuned on a few seeds, or on one kind of world | New seeds for each check, plain and seeded; the lab found a fault that ten seeded worlds had not shown in the plain ones |
| A cure works in the test and not in the program | The test used default settings, or mixed two kinds of results | Read the settings from a thousand real results, and split the numbers by kind; the lab dropped a reverb this way ([[Echo filters for the reverb|Lab/Echo filters for the reverb]]) |
| A change passes every measure and still breaks a special case | Only the measures made for the change were run | Run all tests of the project with the change on, before anyone hears or sees it ([[All the winners at once|Lab/All the winners at once]]) |
| Smoothing hides a jump and spoils something else | The jump has a cause that nobody looked for | Find which value is old or set at once, and start it right ([[Losing a limb without a jump|Lab/Losing a limb without a jump]]) |
| It is right on flat ground and wrong on a slope | Heights and lengths are measured on the map, not along the ground | Work it out as if the ground were flat, then turn the whole result with the ground ([[A paw that stays on the ground|Lab/A paw that stays on the ground]]) |
| A sound is many times slower to make as it fades | Numbers next to zero, which processors handle slowly | Set a value to zero once nobody can hear it ([[Steps on six grounds|Lab/Steps on six grounds]]) |
| An improvement changes what old codes give | The new rule does not ask how old the code is | Store a version with each result, and let each new rule begin at the next one ([[Patches for the music|Ballad Falls/Patches for the music]]) |
| A score rises and the look gets worse | The search found a gap in the score | A second measure that it does not see, and a person |

## Judge the result

Go through these in order, and stop at the first that fails.

1. **Is it valid?** Count failures over many seeds. No fault in `n` seeds does not mean none: the true rate can still be about `3/n`. So 50 clean seeds allow a fault in one world of 17, and 300 clean seeds one in 100. To show that a fault is rarer than one world in 1,000 takes about 3,000 clean ones. Run many cheap checks and not a few complete ones.
2. **Can a person tell them apart?** Put 30 to 100 small pictures or clips side by side, from seeds that nobody chose. Sort them by a trait. If the sorting is hard, the trait does not show.
3. **Where does the generator live?** Plot a few hundred results or more on two measures that do not rise together. In a study of Mario levels, most of the best pairs joined one of form and one of play ([[Measuring variety|Background/Measuring variety]]). Empty corners show what it never makes.
4. **How many kinds are there?** If two random results fall into the same class with a chance of 1 in 20, there are about 20 kinds in practice, whatever the count of seeds says. Rough classes are enough.
5. **Did the change help?** Same seeds, before and after, in one sheet. Then the time on the slowest machine.
6. **Does Mikey like it?** Numbers sort out the bad. They do not choose the good. Show few, far apart, and ask about one thing.

Taste has noise too. In one study, people who rated 75 pictures twice on a scale of seven typically moved by a little under one point ([[Learning taste from choices|Background/Learning taste from choices]]). So show one pair twice in each session of questions. If the answers differ, the two are probably close to equal to that eye, and more questions about them teach little. In simulations, four examples in one question needed fewer rounds than two.

A good test is also to break the generator on purpose. If the audit stays green when a tunnel is walled off, the audit is blind.

## What it costs

- **Rules and noise** cost work by a person and almost no computing. They stay readable for the next session.
- **Simulation** costs seconds for each zone. Coarse grids first, then fine ones, cut most of it. A range that rivers shaped took 4.6 s in the first test and 0.3 s with coarse grids, long steps and noise for the last detail ([[Rivers that made the mountains|Lab/Rivers that made the mountains]]).
- **Solvers** cost little on small, whole-number problems, and the time can jump from seconds to minutes with a small change of the rules or the seed. Give them a limit that counts steps, and a finished answer to fall back on.
- **Search before release** costs hours once, or seconds if a score of the recipe alone has passed a blind test. What ships is a list, and a list is the cheapest generator of all.
- **Trained models** cost data, a graphics card and the promise of equal bits. For these three programs they are tools for making data ahead of time, and not parts of the program.

## What the lab taught

More than 30 experiments are on the page [[Lab]], each with a yes that was fixed beforehand. Six lessons come back in them:

- **A sketch promises too much.** Nearer chords were to move 30 percent less and moved 15 ([[Chords that stay near|Lab/Chords that stay near]]). A rule from a listening study gained nothing ([[Landings on the beat|Lab/Landings on the beat]]). Test against the code of today, not against a simple version of it.
- **The plain trick often beats the famous one.** Four slow waves hid the squares of a pattern better than sets of fitting tiles ([[Tiles that never line up|Lab/Tiles that never line up]]), and a table of ranks made a scatter five times as even in the same time ([[Stones that lie evenly|Lab/Stones that lie evenly]]). Dunes blown by a simulated wind lost to the formula of today ([[Dunes made by the wind|Lab/Dunes made by the wind]]).
- **Speed with the same bits comes first.** Sixteen neighbors at once took a third of the time ([[Gullies sixteen at a time|Lab/Gullies sixteen at a time]]). It needs no new recipe and nobody's eye.
- **Compare each size with the body that has to use it.** Shafts, ledges and gaps were drawn with no look at what the bear can climb.
- **Ask twice, in two ways.** A search said that the first ledges worked, and the game's climbing code got up only 39 of 71 ([[A way back from each place|Lab/A way back from each place]]). Later a count of stuck halls was perfect while the cure had built walls across them, and only a picture showed it.
- **Keep every answer of a person.** Old answers of Mikey, matched to their seeds again, judged a measure for free ([[An exam from Mikey's ears|Lab/An exam from Mikey's ears]]).

## Worth trying in the three programs

The ideas with the best chance, from all the research so far. Numbers 1 to 5 are measured in the [[Lab]], and patches for 1 to 4 lie in the hub's repo, as do the small ones listed at the end. The others each have a first test that can fail.

1. **The same bits on each computer (Broken Friends).** Every world of the test changed with another math library, and a patch cures it while old worlds move by less than 0.01 mm ([[One seed on two systems|Lab/One seed on two systems]]). Shared seeds, replays and all later tests rest on this. Still open: a run of the fingerprint test on Windows.
2. **Caves with noise only at the walls (Broken Friends).** The same meshes with the field 2.5 to 6.5 times as fast ([[Cave walls in a band|Lab/Cave walls in a band]]). Still open: the gain on the laptop.
3. **Rivers that made the mountains (Broken Friends).** The lab's patch makes such a range in 0.3 s, with open valleys and gentler ground ([[Rivers that made the mountains|Lab/Rivers that made the mountains]]). It looks busier than today's land, so it fits best as one more kind. Still open: one fault in each of six zones of 20, and Mikey's eye.
4. **A way back from each place (Broken Friends).** Tested: 99 of 100 worlds have caves that the bear can enter and not leave, because the depth of a shaft was never compared with the 21 m of one full stamina. A patch with ledges, cracks and stairs of stone, together with the one for sealed rooms, leaves 14 of 349 such places in 48 new worlds ([[A way back from each place|Lab/A way back from each place]]). Still open: a hand on the pad, and whether Mikey wants some of these pits.
5. **A shelf of extraordinary seeds (all three).** Tested for Broken Friends: picks from 2,000 recipes take a hundredth of a second, lie 40 percent farther apart than random worlds, and won 6 of 6 blind looks ([[A shelf of the best seeds|Lab/A shelf of the best seeds]]). No score could tell which world is better. Still open: a list of 100 that passes the audit, and Mikey's choice from it. For loops and scenes the score itself has to be tested first.
6. **Breed the generator's small functions (Broken Friends and Ballad Falls).** The world audit and the loop measures are the fast scorers that such a search needs. First test: one function, such as the outline of a rock form, 50 rounds, with a second measure that the search does not see.
7. **Ask Mikey four at a time (all three).** The dials of a new look or a new sound can be found with rounds of four pictures or clips, where the answers choose the next four ([[Learning taste from choices|Background/Learning taste from choices]]). First test: one smog look with four settings, ten rounds, against the hand-tuned one, shown blind.

Small and measured, each with a patch: a zone made in about half the time with the same bits ([[Water that finds its way faster|Lab/Water that finds its way faster]]), rocks and plants with no clumps by chance ([[Stones that lie evenly|Lab/Stones that lie evenly]]), a bear whose arms no longer jump when its gait changes ([[Losing a limb without a jump|Lab/Losing a limb without a jump]]), tunes that end on the home note as they are heard ([[Endings that are heard|Lab/Endings that are heard]]), bars that move whole to fit their chords ([[Tunes that fit their chords|Lab/Tunes that fit their chords]]), a second voice planned for a whole tune ([[A second voice under the tune|Lab/A second voice under the tune]]), and a last chord that lets the tune come home ([[All the winners at once|Lab/All the winners at once]]). For the music and the bear, [[Patches for the music|Ballad Falls/Patches for the music]] and [[Patches for the bear|Broken Friends/Patches for the bear]] say how to take them.

**Repair with the largest piece that can still obey the rule.** An exact method that redrew single notes kept every rule and broke the figures of the tune. Moving whole bars, with nine places to choose from, kept both.

From answers that were thought lost: [[An exam from Mikey's ears|Lab/An exam from Mikey's ears]] rebuilt the loops of old listening albums from their seeds. Keep the seed, the commit and the answer of every listening test in one file, so that each new measure can be held against it.

More for each program: [[New methods for the generator|Broken Friends/New methods for the generator]], [[New methods for movement|Broken Friends/New methods for movement]], [[New methods for the composer|Ballad Falls/New methods for the composer]] and [[New methods for motion|Bent Fables/New methods for motion]].

## Before you finish

- The lines of "what must hold" each have a test, and each test has been seen to fail once.
- The same seed gives the same result twice, in another order, and in a release build.
- Old seeds are unchanged, or the version says that they changed.
- New random values have names and belong to a dial.
- The slowest seed is known, and not only the average.
- A sheet of results from new seeds was looked at.
- The wiki or the plan says what was tried and failed.

## Related pages

- [[Procedural generation|Background/Procedural generation]]: the families of methods, with history and sources.
- [[What to read for each job|Broken Friends/What to read for each job]]: the pages for each part of the game.
- [[Checking generated worlds|Background/Checking generated worlds]]
- [[Lab]]: experiments on these programs, with every yes and no.
- [[Property-based testing|Background/Property-based testing]]

## Sources

The background pages that are linked above hold the outside sources. The tests marked "tested here" were small Python programs, run on December 27, 2026: a thinning of random points on a square of 40 by 40 with its opposite edges joined (average of five runs), and 4,000 random settings of 40 knobs in six groups, where a hero group was set to 0.6 to 1.0 in size and the others to at most 0.2, with a wobble of 0.15. The bound for clean seeds is `1 - 0.05^(1/n)`, for 95% certainty and seeds drawn at random.
