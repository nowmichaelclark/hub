# Patches for the bear

**Patches for the bear** says how a session of Broken Friends can take two changes to the bear's movement. The lab of this wiki tested them. Both change only `rust/game/src/anim.rs`, and each brings a test of its own. The lab does not touch the game's repo. The patches for worlds and caves are a separate matter, listed on [[Findings for the game's sessions|Broken Friends/Findings for the game's sessions]].

The patches fit the game at commit d218014 (pull request 91, December 27, 2026). They do not depend on each other and can go in alone, or both in any order.

## The two patches

| Patch in `lab/motion/limbs/ready/` | What the player sees | Lines added in the code | More |
|---|---|---|---|
| `1-limb-change.patch` | When the bear loses a limb or gets one back, its other limbs go on from where they are. Today an arm can jump 35 cm in one step of 1/60 s. With the patch, 8 cm at most | about 40 | [[Losing a limb without a jump|Lab/Losing a limb without a jump]] |
| `2-crawl.patch` | A bear that crawls on its arms keeps its paw on the ground, on a floor and on slopes. Today the paw goes up to 4 cm into a slope and slides up to 5 cm | about 45 | [[A paw that stays on the ground|Lab/A paw that stays on the ground]] |

If only one goes in, take the first. A limb that jumps is easy to see, and it happens each time the bear comes apart.

## Steps

1. Take the patch file from this wiki's repo and run `git apply --3way` with it in the root of the game's repo. If `anim.rs` has changed since, `--3way` merges what still fits and marks the rest.
2. Run `cargo test` for the crate `game`. All tests of `anim.rs` passed in the lab, 48 old ones and one new one for each patch.
3. Run the game's usual checks for a change to the bear. Use the playtest recorder if it covers a lost limb.
4. Look at it, as the next section says.

## What still needs eyes

- **An arm that gets short.** In a crawl, the arm now gets down to 0.58 of its length for a moment while the body passes over the paw. It could go to 0.8 until now. Watch from the side at normal speed. If the arm looks squashed, the number is the first of `CRAWL_STRETCH`. A larger number brings back a part of the slide.
- **The change of limbs.** Take a leg off a bear that runs, give it back while it crawls, and do it again on a slope.
- **A slope of 30 degrees**, up, down and across, with two arms and with one.

## What the lab could not check

- The lab ran the game's own files, but with a small stand-in for the package `glam`. The patch has not been compiled inside the game.
- The ground in the lab was flat, sloped or gently rolling. Rough rock was not tried.
- Worlds, saves and controls are not touched. No ray is cast more than before.

## Related pages

- [[Findings for the game's sessions|Broken Friends/Findings for the game's sessions]]
- [[New methods for movement|Broken Friends/New methods for movement]]
- [[The bear|Broken Friends/The bear]]
- [[Lab]]

## Sources

- The runs of the lab on December 27 and 28, 2026.
- `rust/game/src/anim.rs` in the repo `nowmichaelclark/brokenfriends` at commit d218014.
