# Zone recipe

The **zone recipe** in Broken Friends is the list of every value that a [[seed|Background/Seeded randomness]] chooses for one zone of the world: sizes, amounts, looks and timings. Rust makes the recipe first, from the seed alone, and then each system of the world generator builds its part of the zone from its part of the recipe. It is the foundation for Mikey's wish that procedural generation controls almost everything in the game (`plan/vision.md`), and its spec is `plan/recipe.md` in the game repo (row S-210, November 15, 2026).

## Why a recipe

Before the recipe, a seed changed where things were in a zone, but not what the zone was like. Every zone had the same relief, the same amount of water, the same sky and the same two rock meshes. The spec counted the values in the code to show this: all 30 values of the terrain settings (`HighlandsParams`) were the same for each seed, the sky and smog had no seeded value at all, and the scatter used the same five prop meshes in every zone.

The code already kept each system's values together in one settings struct, such as `HighlandsParams`, `WaterParams`, `CaveParams`, `ObstacleParams`, `ScatterParams` and `SmokeParams`. A recipe is these structs, filled in by a seed. The water looks were the only part that already chose from weighted lists, and they became the model for the other systems.

## Dials, heroes and knobs

The recipe works from the top down, in three layers.

- **Dials.** A dial is one property of the whole zone that a player can feel, as a number from −1 to 1. Zero is the world as the game made it before the recipe. There are seven dials: `rugged` (round hills or sharp ranges), `wet` (almost dry or lake land), `hollow` (one small cave system or giant chambers), `danger` (few, easy obstacles or many, hard ones), `cover` (bare ground or many rocks and shrubs), `smog` (thin, pale air or thick, dark air) and `strange` (natural or strange colors, looks and shapes).
- **Heroes.** One or two dials in each zone are heroes, and they go far from the middle. The other dials stay near the middle. This follows Kate Compton's warning about "10,000 bowls of oatmeal": when every value is random and independent, every result feels average, so a generator should push a few values far.
- **Knobs.** A knob is one seeded value of one system, with a hard low end and a hard high end. Each knob belongs to one dial, and a dial moves all its knobs in the same direction, so the values of one system do not fight each other. A knob also has a small random part of its own, called the wobble.

The `strange` dial is different. It is never a hero, and it goes from 0 to 1 only. It grows with the number of the zone, so later zones can get stranger, and since December 20, 2026 it also grows in the wildest worlds of the first zone.

**Wildness** comes before the dials (`plan/variety.md`). It is one number from 0 to 1 that says how far the world is from an ordinary one. About 42% of seeds give a calm world and 10% an extraordinary one. Wildness sets how far the dials may go. In the calmest world a hero has a size of 0.15 to 0.35, each other dial gets at most 0.1, and 10% of zones have a second hero. In the wildest world a hero has a size of 0.6 to 1.0, each other dial gets at most 0.25, and 60% have a second hero. The hero's sign comes from a chance for each dial: `wet` goes to the wet side in 65% of zones, for example. All these numbers are data in `DIAL_TABLE` (`rust/worldgen/src/recipe.rs`), and they are first guesses that Mikey has not judged yet.

## How a knob gets its value

A knob's middle value is the tuned default that the game already has, from the settings struct or from a value that Godot shows in the editor. The dial and the wobble then move it toward one of its two ends. The function `value` in `recipe.rs` does this, and it never leaves the hard range.

This keeps Mikey's way of tuning by feel (decision R10) next to the seed. Mikey tunes the table, not one zone. If he says the caves are too narrow, a session moves the middle value for all zones. If he says the zone with the giant chambers was too much, a session moves an end of the range, or makes that dial a hero less often. If he says the bear jumps too low, that is a tuned value of the bear, and the recipe does not touch it. To make this possible, the dev menu and the playtest report show one line for each zone, such as "Seed 7: wet +0.8, hollow -0.2".

Lists of weighted choices, such as water looks, obstacle types or rock shapes, get a second list: a bias for one dial. With `strange` at 1, for example, the spec gives tar and milky water a higher weight and clear water a lower one.

## Draws by name

Each random value in the recipe has a name, such as `water.pond_part`, and its number is a hash of the zone seed and that name. The hash is a 32-bit FNV-1a written in the game's own code, because the hasher in Rust's standard library can give different results between runs and between versions.

Drawing by name matters for the future of the game. If all draws shared one counter, a session that added one new draw would change every draw after it, and so every zone. With named draws, a new knob never changes the value of an old knob. The older systems still use their own salts and counters (for example in `caves/build.rs`), and the recipe leaves them alone so that the existing zones do not change. The spec asks for no `sin`, `cos` or `powf` in the recipe, so that the same seed gives the same recipe on every computer ([[Floating-point determinism|Background/Floating-point determinism]]). One place breaks this rule as of December 25, 2026: the wildness is made with `powf` of the standard library, whose last bits can differ between Linux and Windows.

## Plain and seeded

A recipe has two modes. The **plain recipe** has every dial at 0 and no wobble, so every knob gives back its middle value exactly. It makes the same zone as the game made before the recipe, bit for bit. Tests, speed tests and camera tours use it, so their numbers stay valid. The **seeded recipe** sets the dials from the seed. The game takes the mode from the command line (`--bf-recipe=plain` or `--bf-recipe=seeded`) or from a line of the dev menu. Play uses the seeded recipe by default, and the tests and the bot use the plain one (`default_recipe_seeded` in `terrain.rs`).

A **zone fingerprint** test guards the plain zone (S-217, `rust/worldgen/src/fingerprint.rs`). It hashes the finished zones of seeds 1, 7 and 42, part by part. If a change moves a number, the test names the part, so a session sees which system changed. Before this test, nothing checked that a seed still made the same world: the tests only compared a seed with itself.

## Limits

The spec uses its limits in order, the cheapest first.

1. **Hard ends.** A knob can never leave its range. A session can widen a range only after the world audit and the speed test pass at the new end.
2. **Dials move knobs together.** This is the main tool.
3. **Rules between values.** Each system has a `fix` step that repairs, and does not reject. Examples from the spec: a maximum is not below its minimum, the tall fall is not higher than 60% of the relief, and the smoke front moves slower than the bear walks.
4. **Rules between dials.** A short table of pairs that are bad together. As of December 2026 it has one rule: thin smog shows far terrain, so when `smog` is below −0.5, `cover` drops to 0.5 at most, because many props in a far view cost too much.
5. **Promises and tries.** Later, a zone can have one **trait**, a big named thing with a promise, such as "a fall of 80 m or more". If the finished zone breaks a promise, the recipe is made again with the next attempt number, three times at most, and then without the trait. The number of tries depends only on the seed, so a seed still gives one zone. The spec takes this from Dwarf Fortress, which rejects a world that misses a minimum and logs the reason, and from Spelunky, which builds its path before its rooms.
6. **A log of each failure**, with targets: fewer than 10% of seeds need a second try, and fewer than 1% lose their trait.

## The speed budget

The game must run at 60 frames per second at 1080p on integrated graphics (decision R5), and only Mikey's laptop can measure that. The spec splits the budget three ways. Each system keeps its own GPU target, and a knob can raise only its own system's cost, so if each system fits at the worst end of its own knobs, every mix fits. The view distance is the one shared cost, because thin smog shows more of everything, so its limit is set by the Speed session and not by taste. And the world audit will compute a cost number from each zone's data, such as the water triangles in view or the largest fall's area, with a limit that the Speed session finds on the laptop. A zone over a limit loses detail, not shape. For each system, a **corner test** builds a recipe with every knob of that system at its most expensive end.

## What stays fixed

Some values are never seeded. The scale stays real, with the bear 0.40 m tall (decision R6). The bear's body, controls and tuning stay the same in every zone, because the Tune session needs one bear to tune. Fairness stays fixed: the shortest warning before an obstacle, a safe start point, and a walkable path into each cave. So do the safety margins of shapes, the grid sizes, the zone size of 2 km, the speed budget and the exact maths.

## Status

As of December 25, 2026 (commit aeb43d1), seeded zones differ. The base is the fingerprint test (S-217), the recipe core in `rust/worldgen/src/recipe.rs` (S-218), and one recipe that the caves, obstacles, scatter and smoke edge all read (S-219). This is what each system does with it:

- **Terrain:** eight knobs, such as the relief, the sharpness of the ridges, the erosion and the share of rock ledges. The layout of valleys and ranges is not a knob, because a change of it moves every lake and river ([[How a zone is made|Broken Friends/How a zone is made]]).
- **Water:** four knobs for the number of lakes, ponds and wet rivers. The weights of the water looks are not data yet.
- **Scatter:** three knobs, for the chance of rocks and shrubs and the size of the largest rock.
- **Looks:** one of 15 palettes for each world, eight of them with minerals in the rock, and four knobs for the smog, the height of the sun, the warmth and the brightness.
- **Caves:** the knob table is empty, but the wildness and the dials set the chances of the special rooms ([[Cave shapes in code|Broken Friends/Cave shapes in code]]). The ranges for the sizes and for the number of systems are the same in every world.
- **Rock forms:** the wildness sets their number and which kinds may stand ([[Rock forms|Broken Friends/Rock forms]]).
- **Obstacles and the smoke edge:** nothing yet. Their tables are empty, so the `danger` dial changes nothing.

Traits, promises and second tries are not built. The spec has four questions for Mikey that set the taste and scope: how different two zones are, whether the seed changes how the bear plays, whether a zone can have none of a thing, and when the system work starts. Until he answers, sessions build the option that the spec recommends and write it in `game/assumed.md`.

## Sources

The game repo `nowmichaelclark/brokenfriends`: `plan/recipe.md`, `plan/variety.md`, the `KNOBS` tables in `rust/worldgen/src/`, `rust/game/src/terrain.rs`, `rust/worldgen/src/recipe.rs`, `rust/worldgen/src/fingerprint.rs`, `game/assumed.md` and decisions R5, R6 and R10 in `plan/decisions.md`.

The spec's research summary cites these sources. It was made from search summaries, not from the full texts.

- Gillian Smith and Jim Whitehead, [Analyzing the expressive range of a level generator](https://www.pcgworkshop.com/archive/smith2010analyzing.pdf), 2010.
- Kate Compton, [So you want to build a generator](https://galaxykate0.tumblr.com/post/139774965871/so-you-want-to-build-a-generator).
- Dwarf Fortress Wiki, [World rejection](https://dwarffortresswiki.org/index.php/World_rejection).
- Darius Kazemi, [Spelunky generator lessons](https://tinysubversions.com/spelunkyGen/).
- Risk of Rain 2 Wiki, [Difficulty](https://riskofrain2.wiki.gg/wiki/Difficulty).

## See also

- [[Seeded randomness|Background/Seeded randomness]]
- [[Floating-point determinism|Background/Floating-point determinism]]
- [[Water bodies|Broken Friends/Water bodies]]
- [[Caves|Broken Friends/Caves]]
- [[Smog and the smoke edge|Broken Friends/Smog and the smoke edge]]
- [[Integrated GPU speed|Broken Friends/Integrated GPU speed]]
- [[Terrain erosion|Background/Terrain erosion]]
- [[How a zone is made|Broken Friends/How a zone is made]]
- [[Seeded variety that stays good|Background/Seeded variety that stays good]]
- [[Checking generated worlds|Background/Checking generated worlds]]
