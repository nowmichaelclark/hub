# Swimming

**Swimming** in Broken Friends is the movement state of the teddy bear in water deeper than about a quarter of its height. The bear floats because it is stuffed, paddles slowly, drifts with the current, gets its fur wet, and climbs out at a bank. Water can be thin or very thick (decision R24), and the thickness changes all of these. This page explains the swimming controller of demo 2; the exact defaults live in the code as exported values, which sessions tune from Mikey's notes (decision R10). As of December 25, 2026, row S-163 has built the states, the floating, the paddle, the banks and the wet fur (`rust/game/src/swim.rs` and `wetness.rs`). The swim gait of the limbs, the ragdoll in water and floating lost limbs are planned in row S-170, which waits for Mikey.

## Depth and states

The bear is 0.40 m tall and walks at 1.4 m/s. The controller measures the depth of water at the bear's feet: the water level of the body there, minus the ground height. Three states follow from it.

- **Shallow** (less than about 0.15 m): the bear walks as on land. Thick water slows it.
- **Wading** (about 0.15 to 0.25 m): the bear walks more slowly, and its steps splash.
- **Swimming** (more than about 0.25 m): the bear's feet leave the ground and it floats.

The swim state starts at 0.25 m and ends below 0.22 m. The gap stops the bear from going in and out of the state at the edge.

## Floating

A body in water is pushed up by the weight of the water it moves aside. The bear is mostly stuffing and air, so it floats high. The controller does not compute volumes. It holds the bear's body at a float line below the water surface with a soft spring, so the bear bobs a little after a jump into water.

- The float line is about 0.18 m deep when the bear is dry, so the head and the top of the back stay out of the water.
- Wet stuffing is heavier, so a soaked bear floats about 0.08 m lower.
- Dense liquids, such as mud, lift the bear more, so the float line is divided by the body's density.

## Moving through the water

The bear paddles at about 0.8 m/s in thin water, and at about 1.3 m/s while the jog button is held. The jog uses stamina, as on land (decision R20). Viscosity, a value from 0 to 1 for each body ([[Water bodies|Broken Friends/Water bodies]]), sets how hard the water is to move through:

- the top speed falls, down to about a quarter in the thickest water;
- the bear speeds up and slows down more slowly, so thick water feels heavy;
- the bob of the float spring dies away faster;
- in thick water even the normal paddle uses stamina.

When the stamina is gone, the bear can still paddle slowly and it still floats. In demo 2 the bear cannot sink or drown; that is a taste question for Mikey (`plan/demo-2.md`).

A river moves the bear. The controller adds the flow velocity of the river at the bear's place, from the same per-vertex flow that the water shader uses ([[Water rendering|Broken Friends/Water rendering]]). In a fast river the bear must paddle across the current to reach a bank. Near a waterfall, the falling water pushes the bear down and away ([[Waterfalls|Broken Friends/Waterfalls]]).

## Getting out

The hardest part of most swimming controllers is the bank. The bear checks for ground ahead with a short ray at the water level and one above it.

- If the bank top is less than about 0.30 m above the water and flat enough to walk on, the bear pulls itself up onto it. This takes about 0.35 s, and longer in thick water.
- If the bank is too steep to walk, the bear starts to [[climb|Broken Friends/Climbing]] from the water, as it does from the ground (decision R11). The climb code already works on any surface that a ray can hit.
- If the bank is too high and too smooth to climb, the bear must swim along it to a lower place.

The recorder writes an event when the bear pushes against a bank for more than 3 seconds without getting out, so a session can find banks that trap the bear without asking Mikey (decision R22).

## Wet fur

The bear model already has a wet value from 0 to 1 for each part (decision R17, `rust/game/src/bear_model.rs`): wet fur is darker, flatter and a little shiny. In demo 2 water sets it. Each part whose middle is below the water surface becomes fully wet in 0.3 s. Out of the water, the parts dry slowly; the world is hot, so in the sun a part dries in about a minute, and in a [[cave|Broken Friends/Caves]] it takes three times as long. A wet bear floats lower. Wet parts that weigh more in a tumble are an idea for later (`plan/inbox.md`).

## The body in the water, planned

None of this section is built yet (row S-170). Swimming will change the procedural animation (decision R18). The bear is to dog-paddle: the arms reach and pull, the legs kick, and the body tilts forward. The gait comes from the limbs the bear still has, as on land. Without legs it pulls with the arms only and is slower; with one arm it turns toward that side. Today the missing limbs only lower the speed of the paddle. [[Swimming in land mammals|Background/Swimming in land mammals]] tells how real animals do it.

A bear that tumbles into the water becomes a ragdoll, as on land (decision R11). The plan gives each part of the ragdoll an upward force from its depth below the surface and a drag from the viscosity, so the ragdoll floats and settles. Lost limbs float too, and a river carries them away. [[Buoyancy and drag in game physics|Background/Buoyancy and drag in game physics]] covers the forces, and [[Faults in the running game|Broken Friends/Faults in the running game]] what went wrong with a deep lake and a fast rise.

## Cost

Swimming should cost almost nothing on the GPU: the splash is at most 20 particles, and there are no ripples around the bear yet. The cost of the splash and the wet fur is not measured on the laptop (row S-252). On the CPU, the controller needs two or three ray casts for each physics step and one look-up of the water level, which is a sample from a small grid that Rust makes with the zone.

## Related pages

- [[The bear|Broken Friends/The bear]]
- [[Coming apart|Broken Friends/Coming apart]]
- [[Water bodies|Broken Friends/Water bodies]]
- [[Water rendering|Broken Friends/Water rendering]]
- [[Waterfalls|Broken Friends/Waterfalls]]
- [[Buoyancy and drag in game physics|Background/Buoyancy and drag in game physics]]
- [[Swimming in land mammals|Background/Swimming in land mammals]]
- [[Wet fur, dirt and tears|Background/Wet fur, dirt and tears]]
- [[Springs and smoothing|Background/Springs and smoothing]]
