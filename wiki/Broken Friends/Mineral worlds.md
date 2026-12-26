# Mineral worlds

**Mineral worlds** in Broken Friends are the seeded worlds whose ground, rock layers, smog, water, rock forms and crystals follow one real kind of chemistry. The plan is `plan/mineral-worlds.md` in the game's repo, written on December 25, 2026, after Mikey asked for worlds that follow the science "so that it still feels natural to our universe." That plan marks several lines as unverified. This page holds each world against sources and says what is right, what nature does another way, and what stays a guess.

The page describes the code at commit aeb43d1. Nothing here says that a world is wrong as a game: a guess that looks good can stay. The sources are in the background pages that each part links.

## In short

| World | Backed by sources | Different in nature |
|---|---|---|
| rainbow strata | red from hematite, yellow-brown from goethite, green from iron in wet ground | nothing that matters |
| salt pan | white rock salt, red and orange potassium salt, cubes, pink brine | salt pillars reach about 4 m; the giant of a chimney group in the code is mostly 12 m or more |
| copper | rust cap over green, blue and black copper minerals; blue-green water | blue vitriol grows as crusts, seldom as prisms |
| olivine | green rock inside, dark serpentine, white crusts, black chromite | the open ground turns rust-colored or red |
| sulphur | yellow ground, white frost, black lava, orange-red patches | the strong yellow and green of pools comes from iron |
| violet | lilac and pink lithium mica, purple spodumene from manganese | only sheets and bodies inside other rock, not plains |
| graphite | graphite crust with diamond below, silicon carbide, tar | only calculations; no such world has been seen |

The crystal shapes in `caves/forms.rs` match the usual forms of their minerals, except blue vitriol ([[Crystal shapes|Background/Crystal shapes]]).

## World by world

The colors are in `PALETTES` in `rust/worldgen/src/looks.rs`, the water in `mineral_water.rs`. Except where a line links another page, the facts are on [[Rocks with unusual colors|Background/Rocks with unusual colors]].

### Rainbow strata

Two of the three names hold: hematite is red and goethite yellow-brown. For chlorite as the green, no source was found. One source says that the green comes from iron minerals, and the Utah Geological Survey names glauconite and illite for green and blue rock ([[Soil and rock color|Background/Soil and rock color]]). Green and blue layers can hold as much iron as red ones. They come from ground that was always wet, and the red ones from ground that dried now and then. A stripe is one old layer of soil, so it goes on from hill to hill. The shared layer table of the [[rock forms|Broken Friends/Rock forms]] already does this.

### Salt pan

A sea that dries leaves calcite and gypsum first, then rock salt, and potassium salts last. A cliff that follows this has pale gray at the foot, white in the middle and orange or red near the top. Now the three seam colors have no such order. The red is iron again, as fine hematite.

Flat pans break into polygons with raised rims ([[Dry lakes and salt flats|Background/Dry lakes and salt flats]] has the sizes). The pink water is backed too: living things with pigments color strong brine.

### Copper

The rusty iron cap on top is right, and green malachite, blue azurite and blue to green chrysocolla belong in the oxidized rock with it and below it. In the code the cap follows the height, while the colored layers have no order. Tenorite, a black copper oxide, also belongs in the upper part and is not in the palette. Water that seeps out of such rock can be blue-green. `CopperBlue` lakes fit, and so do `RustOrange` rivers: the Río Tinto in Spain is red from iron, below ores that contain sulfur ([[Colored lakes and rivers|Background/Colored lakes and rivers]]).

For the caves, blue vitriol is the weak choice. It mostly forms crusts and hanging, icicle-like shapes, and seldom free crystals. Dioptase does grow as green columns. One change would follow nature: green columns for the crystals, and vitriol blue as a crust on the walls or as dripstone.

### Olivine

This is the world where nature differs most. Fresh rock from the mantle is olive to yellowish green, but its iron rusts in the open, and real places such as the Tablelands in Newfoundland and Red Mountain in New Zealand are rust-colored to red. Green shows where the rock is freshly broken and in serpentine, which is apple green to black with a waxy shine. Few plants grow on the poor soil.

So an olivine world can stay true with orange or rust on the old flat ground and green in cliffs, fresh slides, caves and stream beds. It would also look less like the copper world. Whether that looks better is a question for Mikey.

The springs are the other surprise. Water that comes out of such rock is strongly alkaline, and in Oman its pools are milky blue, lined with loose white carbonate, with terraces of travertine about 1 m thick. In `mineral_water.rs` the olivine lakes are clear, `CraterBlue` or green. `CraterBlue` is itself a milky turquoise in `water.rs` (0.4 to 1 m of it hides most of the ground below), so its water is close to Oman. `MilkyAlkaline`, which is not in the list for olivine, is a pale gray-green. Only the shore is wrong: `crust_of` gives a `CraterBlue` lake a yellow ring of sulfur, which belongs to a volcano and not to an olivine world. The same yellow ring appears in violet and teal salt worlds. `MilkyAlkaline` gets a white ring, which is what the springs in Oman have. Terraces of travertine are already an idea in the plan, and [[Geysers and hot springs|Background/Geysers and hot springs]] tells how they grow.

### Sulphur

Io backs the yellow ground, the white frost of sulfur dioxide and the black fresh lava ([[Surfaces of other worlds|Background/Surfaces of other worlds]]). Its red patches lie around vents and fade with time, so red or orange is best near a vent and weak elsewhere. Beside one lava flow, frost covers only the slopes that face the lava.

On Earth, molten sulfur turns red above 200 °C, which would suit a hot vent. At Dallol the bright yellow and green pools get their color from iron in acid water, not from sulfur. `AcidYellow` and `RustOrange` fit both ways.

### Violet

The colors are real: lithium mica in pink, purple and yellow, and spodumene that is purple when it holds more manganese than iron. The extent is not. Such rock forms sheets and bodies inside other rock, and one of the largest is about 3 km long and a few hundred meters wide. A whole lilac plain is a free invention, like the strange dial asks for. A truer version is thick lilac bands in gray rock.

### Graphite

The idea comes from calculations of 2005: a crust of graphite, diamond a few kilometers down, silicon carbide in place of ordinary rock, perhaps oceans of tar and a smoggy air. No carbon planet has been confirmed. The most similar world that a probe has seen is Titan, with orange haze, dunes and seas of methane. Its dunes, about 100 m high and very long, fit this world.

Large lakes are thin black oil, because thick tar tires the bear. Nature offers another kind of lake: the Pitch Lake in Trinidad, about 41 ha, is firm enough to walk on, with a cracked and gently rolling skin, long pools of rainwater and a few soft spots where fresh pitch wells up ([[Tar seeps and asphalt lakes|Background/Tar seeps and asphalt lakes]]). It would be ground to cross, with soft spots as the danger. About 4 cm of asphalt may be enough to hold a large animal, so a trap does not have to be deep.

## Frost on the heights

Three worlds have a cover of their own on the highest ground (`ends` in `looks.rs`): rust in copper, sulfur dioxide frost in sulphur, and metal frost in graphite. Only the last one follows the mountains of Venus. The idea is sound, and so is the word maybe: sulfides of lead and bismuth fit best, and nothing is proved.

On Venus the line is not level. On the highest range it lies about 3.5 km higher on one side than on the other, probably because the wind loses the material on its way over the mountains. A coat that starts lower on the side that the wind hits, and higher behind the ridge, would be closer to this than the present rule, which starts at the same height all round, with patches at its edge. The rock forms already have a wind direction for each world (`wind_dir` in `rocks/mod.rs`). The ground colors in `highlands.rs` do not read it.

## Chimneys

`chimneys` in `rocks/kinds.rs` follows Lost City closely: a giant of 12 to 22 m times a factor of at most 1.7, smaller ones around it, fingers that go straight up from the walls, and flat ledges. [[Mineral chimneys|Background/Mineral chimneys]] backs all of these, and the 60 m of the plan.

- **Height by world.** The tall kind is white carbonate that grew under a sea, which fits olivine worlds. Metal chimneys are mostly under 8 m, and the tallest known was about 45 m before it fell. Salt pillars in the open air reach about 4 m. The code uses one size for all.
- **Color by age.** Active carbonate is bright white. Old towers are gray-brown, pitted and knobby. At Dallol, new salt is white and turns green, yellow and at last red-brown. A seeded age for each tower would give one group several colors.
- **Lake towers.** Tufa towers up to 9 m stand on dry land beside Mono Lake, because the lake fell. This is the best real model for chimneys on a dry shore.

## Blades

`blades` in `rocks/kinds.rs` makes rows that run nearly from east to west (the wind of the world turns them a little) and lean to the noon sun. [[Penitentes|Background/Penitentes]] backs both, and gives 1 to 5 m for snow on Earth and about 500 m for Pluto. The distance between rows was about half of the depth in a calculation for Europa. The code uses 1.9 to 2.6 m plus about a quarter of the height, so tall blades stand closer than in that calculation, and short ones farther apart.

Blades of sulphur or salt stay a guess. Penitentes need a solid that turns to vapor in cold, dry and still air, and rock salt does not. Rain cuts sharp crests into salt, but the grooves are about 3 cm wide, and tall pillars of salt are rare and need a cap of other rock. In a sulphur world the blades can be the white frost, since frost of sulfur dioxide does turn to gas on Io. For a salt world, the source gives capped pillars and a skin of small sharp crests.

## What a builder can take from this

The first two are small faults against the plan's own rule. The rest are choices.

1. Give `CraterBlue` its yellow ring only in sulphur worlds, and a white ring in olivine worlds.
2. Do not use blue vitriol as a free-standing crystal. Its place is a blue crust.
3. Put orange on the old, flat ground of olivine worlds, if Mikey likes it.
4. Let the metal frost of graphite worlds start at another height on each side of the wind.
5. Give carbonate chimneys the tall size, and salt ones a small size.
6. Try one large pitch lake that the bear can walk on in a graphite world.

## Still open

- No source shows blades of sulphur, and none was found for the amount of each water in `mineral_water.rs`.
- The colors in `looks.rs` are choices. Sources say which hue belongs to which mineral, not how strong it is under brown smog. Mikey's eye decides.
- "Teal salt" has no named mineral in the code, so there was nothing to check beyond the salt itself.

## Sources

- The game's repo at commit aeb43d1: `plan/mineral-worlds.md`; `looks.rs`, `mineral_water.rs`, `rocks/kinds.rs`, `rocks/mod.rs` and `caves/forms.rs` in `rust/worldgen/src/`.
- The background pages named above, which hold the outside sources. They were read on December 26, 2026.

## Related pages

- [[Rock forms|Broken Friends/Rock forms]]
- [[Zone recipe|Broken Friends/Zone recipe]]
- [[Water rendering|Broken Friends/Water rendering]]
- [[Unverified lines of the plan|Broken Friends/Unverified lines of the plan]]
- [[Color palettes for game worlds|Background/Color palettes for game worlds]]
