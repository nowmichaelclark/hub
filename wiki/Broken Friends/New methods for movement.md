# New methods for movement

**New methods for movement** collects ideas from research on animation that could serve the bear of Broken Friends and later friends, with a verdict for each. The bear moves by code alone, as [[The bear|Broken Friends/The bear]] describes (decision R18), so methods that play recordings or need long training are measured against that. The tests of December 27, 2026 were small programs outside the game. The code was read at commit 625695c, and nothing in it was changed.

| Idea | Verdict |
|---|---|
| Fade out the jump when the limbs change | [[In the lab|Lab/Losing a limb without a jump]]: the jump is real, up to 151° in a step. A cure at its source beats the fade |
| Shift the body over the limbs that are left | A check, and a rule for friends with four legs |
| An arm that may get shorter in the crawl | [[Tested in the lab|Lab/A paw that stays on the ground]]: the paw no longer sinks 19 mm into the floor. With a body that lies along the slope it holds on 30 degrees too |
| Sounds of steps made by code | [[Tested in the lab|Lab/Steps on six grounds]]: six grounds, no two steps alike, almost no work. Not heard yet |
| Other friends on the bear's walk | [[Tested in the lab|Lab/One walk for many bodies]]: all sizes walk and run. Short legs need a smaller hop on one leg |
| A clock for each leg that feels the load | Good for four legs, no gain for the bear |
| Slow noise for a bear that stands | Small gain |
| A single leg with its own rhythm | An idea for a tilted, limping look |
| A slide over steep edges, a way out of a tumble, speed that lasts in the air | [[Tested in the lab|Broken Friends/Approaches to movement]]: worth building |
| Knees and a skeleton | [[Tested in the lab|Lab/Stiff legs on real ground]]: no gain, a lower body cures the gap |
| A body that physics moves all the time | [[Tested in the lab|Lab/A bear moved by physics]]: it works, but the limbs stop mattering |
| Motion matching | Not for the bear |
| Learned controllers | Not for the bear |

## A change of limbs without a jump

**The find.** When the set of limbs changes, `update` in `anim.rs` puts the contacts of the new gait on the ground in the same step. The lying pose of the body eases in (`lie`, at a rate of 5 a second), but an arm that hung and swung a step before is aimed at its place on the ground at once, because its weight changes from `arm_weight` to `leg_weight` and both can be 1. From reading the code, the arm can turn by a large angle in one step of 1/60 s. This was not seen in the running game. Most limbs are lost in a tumble, while the ragdoll is shown, so it may matter only when a thread wears through during a walk or when a limb is sewn on.

**Tested in the lab.** The game's own code does jump. The fade below tames the arms but drags the feet over the ground. Three small changes at the source do better and cost nothing; the patch is in the hub ([[Patches for the bear|Broken Friends/Patches for the bear]]). Use those. The fade may still suit the return from the ragdoll, which was not tried.

**The idea.** The offset that fades, from [[Motion matching|Background/Motion matching]]. At the change, remember the rotation between the pose shown last and the new pose, for the body and for each limb, and let it go to zero in 0.2 to 0.3 s. For each limb this is one quaternion, one axis with an angle, and one timer:

```text
on a change:  d = shown_last * inverse(new);  axis, x0 = axis and angle of d (at most half a turn)
              v0 = speed of the angle, or 0 if it points away from the new pose
each step:    u = min(t / T, 1);  c = v0*T
              x = (2*x0 + c)*u^3 - (3*x0 + 2*c)*u^2 + c*u + x0
              shown = rotation(axis, x) * new
```

It costs a few dozen operations for a limb, changes nothing when no fade runs, and also covers the return from the ragdoll and the start and end of a climb. The curve was checked: it starts at the old place with the old speed and ends at zero with speed zero.

**What to measure.** A test in `anim.rs` that takes away each limb during a walk and gives the largest turn of any limb in one step, before and after.

## Weight before timing

Three-legged dogs carry 52% of their weight on a single front leg, and dogs with one hind leg shift their trunk forward ([[Gaits from oscillators|Background/Gaits from oscillators]]). A robot without its front legs simply fell over.

**The test.** A flat body the shape of a small dog, on four springs with a clock for each leg, after the rule of Owaki and Ishiguro, started from 24 random positions of the legs at three speeds.

| Case | Result |
|---|---|
| Four legs, clocks that feel the load | A trot from all 24 starts at each speed; the body did not rock |
| Four legs, clocks that feel nothing | The random start stayed; the body rocked by 6° |
| Three legs, weight in the old middle | The body leaned by 24° to 34° in both cases |
| Three legs, weight over the middle of the three feet | Lean near 0°; it rocked by 8° to 9° with the feeling clocks and by 9° to 10° without |

So with a leg missing, the place of the weight did nearly all of the work, and the clocks did little.

**For the bear.** With one leg, `contact_home` already puts the foot near the middle of the body. The same rule could serve any later body: put the center of mass over the average of the feet that stand, and lean the trunk until it is there.

**For friends.** `plan/inbox.md` has the idea of other friends from the same code. A friend with four legs could use the clocks in place of a table: `phase += dt * (w - s * N * cos(phase))`, with `N` from the share of the weight. Walk, trot and the change between them then need no table, and it repeats exactly from the same start if the sine and cosine come from the game's own `detmath`.

## Small things

- **Standing.** `idle_sway` adds two sine waves, at 0.17 and 0.23 swings a second. The pattern repeats after 100 s, but it looks regular much sooner. Smooth noise at about 0.2, 0.4 and 0.8 a second for the body, the head and the paws is the classic cure, and twice the rate at each joint further out looked right in an old study ([[Timing of natural movement|Background/Timing of natural movement]]).
- **Limping.** Dogs with one front leg hop on it at its own steady rate while the hind legs walk. The bear hops on one leg with its arms out. Arms that move at a rate of their own, and not with the hop, may look less like a machine.

## Not for the bear

- **Motion matching** needs recordings of the body that it moves. There are none of a teddy bear with four stiff limbs, and the bear's pose already costs little.
- **Learned controllers** would drive the ragdoll and could learn to walk with any set of limbs. They need days of training for each change of the body, and the physics of the game would have to be copied into the training. *ARC Raiders* used them well for heavy machines, with a team of five to ten people for years ([[Learned controllers for simulated characters|Background/Learned controllers for simulated characters]]). The table in `limbs.rs` does the same job for the bear and can be tuned by hand.

## Related pages

- [[Approaches to movement|Broken Friends/Approaches to movement]]
- [[The bear|Broken Friends/The bear]]
- [[Coming apart|Broken Friends/Coming apart]]
- [[New methods for the generator|Broken Friends/New methods for the generator]]
- [[What to read for each job|Broken Friends/What to read for each job]]

## Sources

The tests of December 27, 2026, described above. In the game repo `nowmichaelclark/brokenfriends` at commit 625695c: `rust/game/src/anim.rs`, `rust/game/src/limbs.rs`, `plan/decisions.md` and `plan/inbox.md`.
