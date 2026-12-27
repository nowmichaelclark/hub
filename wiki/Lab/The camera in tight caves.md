# The camera in tight caves

**The camera in tight caves** is an experiment on Broken Friends (December 27, 2026). It asks where the camera ends up when the bear is in a narrow tunnel: in rock, inside the bear, or turned away from the look of the player. The game's own check looks at the widest rooms only. The rules of the camera were built again outside the game and tried at 63,000 places in 32 worlds. They hold. The fault is in the alarm: on walls the game's camera probe reports rock that the player never sees.

## The question

Row S-171 of the game's plan says that a narrow cave tunnel "holds the bear and the camera". In one of six caves with two mouths, the best way has a place under 2 m wide ([[Rooms that no one can reach|Lab/Rooms that no one can reach]]). The yes was fixed beforehand. There is something to cure if one look in 1,000 or more has rock in it, or if in 5 of 100 places a quarter of the looks is **taken**: the bear shows less than half, or the camera adds more than 5 degrees to the look.

## The rules

They are in `follow_camera.rs`, `motion.rs` and `camera_probe.rs` at commit 4dfe215:

- The camera wants to be 1.8 m from a point 0.38 m over the feet of the bear.
- It stays 0.2 m from the rock of the cave field, and a ball of 0.13 m round it must not touch the meshes.
- Nearer than 0.9 m it bends up, to 0.2 m over that point, and the bear fades from 0.38 m to 0.2 m.
- Only with no free place at all it lifts the look, up to 85 degrees, or turns round the bear.

## How it works

`lab/src/camera.rs` runs these rules on the game's cave field and on the meshes that the bear and the camera touch. The mathematics of the bend is the game's own file. The bear stands on the floor of each tunnel every 6 m, at the narrowest place of the plan, beside the nearest wall, and hangs on that wall 1.2 m up. As in the game's check, the camera then looks in 24 directions at three heights, until it is at rest.

## Results

| The bear | Places | Rock, by the game's probe, in 1,000 looks | Looks with the bear hidden | Places where a quarter is taken |
|---|---|---|---|---|
| in the middle of a tunnel | 33,906 | 0.15 | 0.1 percent | 0.1 percent |
| beside a wall | 16,035 | 0.16 | 0.5 percent | 0.1 percent |
| hanging on a wall | 13,420 | 8.7 | 24 percent | 48 percent |

**No, there is nothing to cure in the camera** for a bear on its feet. Tunnels of 1.25 to 1.5 m radius do as well as those of 1.5 to 2 m. Only the 145 places with a radius under 1 m are worse, with 1.4 percent of the places taken.

On a wall both limits are passed, and both have a harmless cause:

- **The bear is hidden when the player looks away from the wall.** Then the camera must fit between the bear and the rock, and 41 percent of these looks hide the bear. That is what the game wants: the look belongs to the player. With the camera on the side of the air, the bear is hidden in 0.1 percent.
- **The rock is a false alarm.** In 99 of 100 of these looks the camera is 7 cm or more in front of the mesh, and nothing of the mesh is between it and the bear.

## The false alarm

The probe asks the cave field for the floor under the camera. The meshes have one point for each meter, so their walls are not quite those of the field. A bear on a wall is held by the mesh and can be a few centimeters inside the field. The field then says "in rock", and the probe goes up from there to the next air. It reported a camera 1.4 m under the ground that was 8 cm in front of the wall. The row of the plan has one such case, on plain seed 12.

These clips count for the limit of the build. So a bot that climbs in caves can fail a build for a fault that nobody can see.

## What stays open

- The program is not the game. The four places that the plan names could not be used as a check: the caves were made anew since, and three of the four points now lie in solid rock. The widest rooms, where the game's own check passes, were clean here too.
- The camera is at rest in each look. Jumps of the camera while the bear walks were not measured.
- Loose stones, crystals and other bears were left out. At four places on a wall the test had put the head of the bear into the roof, and these say nothing.
- S-171 may be a matter of the bear and not of the camera: the bot climbed and fell there again and again.

## For the game

- **The probe:** in a cave, count `below_ground` and `near_plane` only when the mesh agrees: a face of the mesh lies between the look point and the camera, or touches the box of the near plane. Both questions are asked in the probe already (`blocked`, `in_shape`).
- **The check:** `cave_camera_check.rs` can stay with the widest rooms. The narrow ones are no harder.

To repeat: `lab/setup.sh`, then in `lab/` `cargo run --release --bin cave_camera -- 201-204`. The output is in `lab/results/e14-camera.txt`.

## Related pages

- [[Lab]]
- [[Rooms that no one can reach|Lab/Rooms that no one can reach]]
- [[Third-person cameras|Background/Third-person cameras]]
- [[Findings for the game's sessions|Broken Friends/Findings for the game's sessions]]

## Sources

- The runs of December 27, 2026, on a cloud computer.
- The game's code at commit 4dfe215, and row S-171 of its plan.
