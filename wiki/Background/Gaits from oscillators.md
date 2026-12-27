# Gaits from oscillators

---

**Gaits from oscillators** are ways of walking that arise when each leg has its own small clock, and the clocks speed up or slow down until the legs fit together. Animals are thought to have such clocks in the spinal cord, where they are called central pattern generators. In robots and animation, they replace a table that says which leg moves when.

There are two families. In one, the clocks are tied to each other by rules that pull them toward a wanted pattern. In the other, there is no tie at all: each clock only feels the weight on its own foot, and the pattern forms through the body. The second kind changes from a walk to a trot and a gallop by itself as the speed rises, and it has kept a six-legged robot walking after two legs were taken off. Both are a few lines of code and cost almost nothing to run.

| **Gaits from oscillators** | |
|---|---|
| Type | Coordination of legs |
| State | One angle, the phase, for each leg |
| Coupled kind | Each pair of legs is pulled to a set difference of phase |
| Load feedback kind | `phase speed = w - s * N * cos(phase)` |
| Cost | A few operations for each leg in each step |
| Random numbers | None, but the start decides between patterns |

**Contents**

- 1 Phase and gait
- 2 Coupled clocks
- 3 Clocks that feel the load
  - 3.1 The rule
  - 3.2 A body of three motions
  - 3.3 Lost legs
- 4 What three-legged dogs do
- 5 Use in animation
- 6 Limits
- 7 See also
- 8 References

## Phase and gait

The phase of a leg is an angle that goes once around for each step. A common choice is that the foot is in the air while the sine of the phase is positive and on the ground while it is negative.[1] A gait is then a set of differences. In a trot, the legs on a diagonal have the same phase and the two diagonals differ by half a turn. In a bound, the front legs move together, and so do the hind legs.

## Coupled clocks

The simplest coupling pulls each clock toward its neighbors. If `D[i][j]` is the wanted lead of leg `j` over leg `i`, then

```text
phase[i] += dt * (w + sum over j of k * sin(phase[j] - phase[i] - D[i][j]))
```

The sine is zero when the difference is right and pushes back when it is not. To change the gait, the program changes `D`, and the legs drift into the new pattern without a jump. A larger `k` makes the change faster.

A preprint by Norihisa Namura and Hiroya Nakao of 2024 designs the pull so that a six-legged robot goes from a wave to a tetrapod gait and then to a tripod gait. A pull that is an odd function, like the sine, always keeps a resting point at half a turn, so it can lead into the tripod but cannot leave it; the authors switch to an even function for the way out. In simulation each change took between six and seven steps. (Preprint, not peer reviewed.)[2]

## Clocks that feel the load

### The rule

Dai Owaki and Akio Ishiguro built a four-legged robot with no tie between the legs, reported in Scientific Reports in 2017. Each leg has one motor, a pressure sensor in the foot, and one line of control:[1]

```text
phase_speed[i] = w - s * N[i] * cos(phase[i])
```

`w` is the wanted speed, `N` is the force on the foot and `s` is the strength of the feedback. The second term holds a loaded leg near the middle of its time on the ground. A leg that carries weight stays down, and a leg without weight swings on.[1] Because the body tips when one leg lifts, the other legs feel it, and this is the only way that they learn of each other.

With `s` fixed and only `w` raised, the robot went from a walk at 6 radians a second to a trot at 9 and a gallop at 26. Around 12 to 17 more than one pattern was possible, and the change came at another speed on the way up than on the way down, as in animals.[1] The trot and the gallop each used the least energy in their own range of speeds.[1]

### A body of three motions

A preprint of 2013 by Atsushi Tero and colleagues, among them Ishiguro, shows why this works. It describes the body by three swinging motions only: roll from side to side, a twist between front and rear, and pitch forward and back. Each is a damped spring that the legs push. The stiffness of the roll and of the twist decides which gait follows the walk. With a softer twist the model goes from a walk to a trot, as a horse does, and with a softer roll it goes to a pace, as a camel does. (Preprint, not peer reviewed.)[3]

### Lost legs

In 2017, Owaki and colleagues used the same idea for a six-legged robot, with one more term: a leg about to swing also waits for its neighbors to take the weight. From any start it settled into a gait with four feet on the ground, and into the tripod at a higher speed, in ten of ten trials. Then both middle legs were removed. With no change to the program the robot went on as a four-legged walker or trotter, again in ten of ten trials.[4] Without the added term, the legs often found no regular pattern.[4]

A simulation of 2022 by Akira Fukuhara and colleagues came to a similar result with simple switches in place of clocks. The insect-like robot walked without its middle legs and without its hind legs. Without the front legs it fell forward.[5]

## What three-legged dogs do

Zoe Self Davies, A. L. Savage and James Usherwood filmed twelve dogs that had lost a leg, for a study in the Proceedings of the Royal Society B in 2026. At high speed all of them used one pattern with three beats, like a gallop.[6] At low speed some kept it and slowed down. Others split: the complete pair of legs walked, each half a turn from the other, while the single leg hopped at its own nearly constant rate, at times more than once in a step of the pair.[6] The authors call this uncoupled walking. A leg that has no partner must throw the body up and catch it, and the time in the air does not get longer when the dog goes slowly.[6]

The weight moves as well. A single foreleg carried 52% of the weight, and a single hind leg 30%.[6] An earlier study with one hind leg held up found that the whole trunk changes its posture.[7]

## Use in animation

A hand-animated or procedural creature has no force on its feet, but the rule needs only an estimate. The program can compute how the weight is shared from the place of the center of mass and of the feet that are down, and pass that as `N`. The phase then sets each foot: its height while the sine is positive, and its travel backward along the ground while it is negative. The speed of travel sets `w`.

Two things matter before the timing. A body whose center lies outside its remaining feet tips over with any gait, so the trunk has to shift toward the feet that are left, as the dogs do.[7] And a single leg without a partner keeps its own rate at low speed.[6]

## Limits

- **Start and result.** Several patterns can be stable at the same speed, and the start decides.[1] The same start gives the same result.
- **Slow and fast ends.** In the model of 2013, a very low speed stops the legs, and at a very high speed no pattern holds.[3]
- **No footholds.** The rule sets when a foot moves, not where it lands.
- **Two legs.** For a body on two legs there is little to find out: they alternate or move together. The gain comes with four legs or more.

## See also

- [[Gaits for a body with missing limbs|Background/Gaits for a body with missing limbs]]
- [[Body size and gait|Background/Body size and gait]]
- [[Procedural animation|Background/Procedural animation]]
- [[Learned controllers for simulated characters|Background/Learned controllers for simulated characters]]
- [[Polyrhythm and phase music|Background/Polyrhythm and phase music]]

## References

1. Owaki, D.; Ishiguro, A. (2017). ["A Quadruped Robot Exhibiting Spontaneous Gait Transitions from Walking to Trotting to Galloping"](https://doi.org/10.1038/s41598-017-00348-9). *Scientific Reports*. doi:10.1038/s41598-017-00348-9.
2. Namura, N.; Nakao, H. (2024). ["A Central Pattern Generator Network for Simple Control of Gait Transitions in Hexapod Robots based on Phase Reduction"](https://arxiv.org/abs/2404.17139). Preprint, not peer reviewed.
3. Tero, A.; Akiyama, M.; Owaki, D.; et al. (2013). ["Interlimb neural connection is not required for gait transition in quadruped locomotion"](https://arxiv.org/abs/1310.7568). Preprint, not peer reviewed.
4. Owaki, D.; Goda, M.; Miyazawa, S.; et al. (2017). ["A Minimal Model Describing Hexapedal Interlimb Coordination: The Tegotae-Based Approach"](https://doi.org/10.3389/fnbot.2017.00029). *Frontiers in Neurorobotics*. 11. doi:10.3389/fnbot.2017.00029.
5. Fukuhara, A.; Suda, W.; Kano, T.; et al. (2022). ["Adaptive Interlimb Coordination Mechanism for Hexapod Locomotion Based on Active Load Sensing"](https://doi.org/10.3389/fnbot.2022.645683). *Frontiers in Neurorobotics*. doi:10.3389/fnbot.2022.645683.
6. Self Davies, Z. T.; Savage, A. L.; Usherwood, J. R. (2026). ["Locomotion on three legs: the tripedal gaits of canine amputees"](https://doi.org/10.1098/rspb.2025.3159). *Proceedings of the Royal Society B*. 293 (2069). doi:10.1098/rspb.2025.3159.
7. ["Kinematic adaptations to tripedal locomotion in dogs"](https://doi.org/10.1016/j.tvjl.2015.03.003). *The Veterinary Journal*. 204 (2): 192–200. May 2015. doi:10.1016/j.tvjl.2015.03.003.
