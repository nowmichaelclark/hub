# Rivers that made the mountains

**Rivers that made the mountains** is an experiment on the ground of Broken Friends (December 27 and 28, 2026). The game draws its mountains from noise and then digs and fills until water can run through them. The experiment lets rivers wear a rising land down, so the valleys fit the water from the start. It takes 0.3 s for a zone, the rivers find open valleys, and the ground that is steeper than 50 degrees shrinks to a third. In the first round, six of 20 zones had one spot that the game's own audit does not allow, against three today. A second round cured those, and then judged 30 new zones: eight have such a spot, against six today. It is ready as a second kind of land, not as a replacement.

## The question

A yes needed all three:

- The model takes less time than the noise that it replaces took on one thread, 1.5 s.
- The step that makes room for the water moves half the ground or less.
- The game's audit of 20 zones finds no more faults than today.

## How it works

The land rises, water cuts it, and soil creeps down the slopes. How fast water cuts depends on the area that drains through a place and on the slope there: the [[stream power law|Background/Landscape evolution solvers]]. The model works on 3 by 3 km, wider than the zone, so no valley ends at the edge of the world.

- **Large steps.** Each cell gets its new height from the cell that it drains to, in one pass from the coast up. This implicit step stays stable however long it is, and the ground needs 30 of them on a coarse grid and 8 on each finer one, down to 8 m.
- **Soft hills.** Creep decides how far apart the small valleys are. With 25 m they lie 200 to 400 m apart.
- **Flat floors.** Real rivers fill their valleys with gravel. Ground that is not far over its river comes down to it, which leaves room to walk.
- **Lakes on purpose.** Rivers leave no hollow behind, so such a land has no lakes. The model keeps the ground of two lakes flat while the rivers cut, all valleys around lead to them, and they are dug out at the end.

The game's own gullies then draw the fine detail, with a weaker setting, and all later steps run as before.

## Results

Plain zones 1, 2, 3, 7 and 42, one thread:

| | Today | With rivers |
|---|---|---|
| Ground in closed hollows before the water | 19 to 23 percent, 6 to 20 m deep on average | 4 to 7 percent (the two lakes), 1 m |
| Ground moved for the water, on average over the zone | 0.37 to 0.72 m | 0.12 to 0.28 m |
| Slopes under 35 degrees | 23 to 32 percent | 38 to 50 percent |
| Slopes over 50 degrees | 36 to 46 percent | 10 to 18 percent |
| Largest lake | 29 to 55 hectares | 8 to 14 hectares |
| Hack's exponent (real rivers 0.5 to 0.7) | 0.26 to 0.39 | 0.42 to 0.43 |
| Time of the model | none | 0.30 s |

![Zones 2 and 7 from above, 2 km wide: today above, made by rivers below](two-zones.jpg)

- **Time:** yes. Even after [[Gullies sixteen at a time|Lab/Gullies sixteen at a time]] the noise takes 0.4 s, and the model is faster.
- **Ground moved:** yes in four of five zones. In zone 42 it is three quarters.
- **Audit:** no. Sunken falls, steep pillars and ribs in the banks got much rarer: the count of steep spikes at falls went from 343 to 42 and that of ribs from 1,844 to 359. But six zones have one spot over a limit, such as a river on a wall, a buried fall or a dry lake mouth. Today three have one, all of them in a fall. The part of the audit for caves was not run, because it takes minutes for each zone.

## What broke first

- **A solver that only cut.** The first one treated creep as slow cutting. The land looked like crumpled foil, with straight valleys to a square coast. Real creep, a wider model and a little chance in the direction of the flow cured it.
- **The old gullies on the new land.** They are 300 m wide and made the ground steeper than today. They now draw only what is smaller than the model's valleys.
- **Creases beside the flat floors.** Two neighbors can drain to rivers at different heights, so the floor jumped by up to 27 m between them. The amount is now smoothed over 30 m.
- **Rockfalls as dams.** They gave ponds of one hectare. The planned lakes work better.

The [[analytical solution|Background/Landscape evolution solvers]] of 2024, which jumps to any age at once, was planned as a rival. For a land that is as old as this one it gives the same steady shape as one very long implicit step, so it would only help with young land, and it was not built.

## The second round: curing the faults

The second round (December 28, 2026) worked on the game as of commit d218014. The causes were looked for on zones 1 to 20 only, and the verdict was to come from zones that nobody had looked at. A yes needed no more zones with a fault than today's mountains have.

| Fault | Cause | Cure |
|---|---|---|
| A river buried in its own fall, or water in the air over a gentle slope | A fall 5 m high could be 70 m wide | At most six times as wide as high, not twelve |
| The start in water | The start looked for dry ground 2 m around it, and here the flat places have rivers | It looks at all of the 3 m that the audit checks |
| A lake that looked dry where its river came in | A shelf of a hand's depth | Half a meter of water from 5 m off the shore |
| A river along the edge of a cliff | The planned lakes were dug 24 m deep, so the rivers had to drop as far at their shore | 14 m |

The steps that the game got in the meantime for the rims of its canyons and seas run on this land too. They cured none of the six spots alone.

**The first verdict was a clear no.** On zones 21 to 50, six had a fault in the part of the audit for water alone, and none of today's. That showed the deep lakes, which zones 1 to 20 had hidden with a single case. Since the cure was then made on those zones, they could judge no more.

**The second verdict is a narrow no.** On zones 51 to 80, eight had a spot over a limit: two falls over a gentle slope, a buried fall, two rough shores, a hole in a river, a river on a wall and a closed way to a cave. Today's mountains had six in the same zones, half of them at falls. With so few cases the two are about even, but the rule was set before, and eight is more than six. The ground of such a zone takes 1.3 to 1.5 times as long to make as that of a plain one, 2.3 s on four threads. It also has a quarter of the lake water: 13 hectares in a zone, against 53.

![Zone 2 from two hills: today left, made by rivers right. A drawing with sun and shadow, not the game's own picture](from-a-hill.jpg)

## For the game

The newest patch is `lab/patches/today/9-river-ranges.patch`; [[Patches for the worlds|Broken Friends/Patches for the worlds]] says how to take it. The call `evolve::turn_on` sets all that belongs to this land. The first version is `lab/patches/04-river-ranges.patch`. Both add a new file `evolve.rs` and one setting, `evolve` in `HighlandsParams`, which is off. With it off every world stays as it is.

The picture shows what the numbers do not. Today's land has a few large faces and calm places. The new one has many valleys of one size and looks busier. So it fits best as one more kind of land, with its own names and looks. The setting `age: 0.4` gives a young land with high plains where 65 to 78 percent of the ground is under 35 degrees, which suits walking.

Before it can ship, Mikey has to walk through it. To repeat it: `lab/setup.sh`, then in `lab/` `cargo run --release --bin river_ranges` and `--bin river_audit` (slow, about three minutes for each part of the audit).

## Related pages

- [[Lab]]
- [[Landscape evolution solvers|Background/Landscape evolution solvers]]
- [[River network laws|Background/River network laws]]
- [[New methods for the generator|Broken Friends/New methods for the generator]]
- [[Water that finds its way faster|Lab/Water that finds its way faster]]

## Sources

- The runs of December 27 and 28, 2026; `lab/results/e4-river-ranges.txt`, `lab/results/e4-audit.txt` and `lab/results/e9-river-audit.txt`.
- The methods and papers are on the pages Landscape evolution solvers and River network laws.
