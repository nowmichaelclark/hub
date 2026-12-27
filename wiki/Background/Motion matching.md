# Motion matching

---

**Motion matching** is a method of character animation that plays recorded motion from a large database and, several times a second, jumps to the frame that best fits what the character is doing and where the player wants it to go. No artist draws a graph of states and transitions. The program describes each frame by a short list of numbers, describes the wish of the player in the same way, and searches for the nearest frame.

The method gives natural movement because everything it plays was recorded. Its price is memory and the need for recordings. Research since 2020 has replaced the database with small neural networks, added obstacles to the search, and in 2026 put large generative networks in its place on strong graphics cards. One part of it, the smooth cut between two motions, is useful in any animation system, also in one with no recordings.

| **Motion matching** | |
|---|---|
| Type | Data-driven character animation |
| Input | Recorded motion, one feature vector for each frame |
| Search | Nearest vector, for example every 10 frames |
| Typical vector | 27 numbers for walking and running |
| Time of one search | About 0.2 ms on one processor core for 100,000 poses |
| Memory | Tens to hundreds of megabytes, or a few with networks |
| Random numbers | None |

**Contents**

- 1 The method
  - 1.1 Features
  - 1.2 The search
- 2 Cutting without a pop
  - 2.1 The offset that fades
  - 2.2 Costs and faults
- 3 Networks in place of the database
- 4 Obstacles
- 5 Generative models
- 6 Limits
- 7 See also
- 8 References

## The method

### Features

A paper by Daniel Holden and colleagues, published in ACM Transactions on Graphics in 2020, gives the method in a compact form. For walking and running, each frame has a vector of 27 numbers: where the body will be on the ground 20, 40 and 60 frames later and which way it will face, the positions and speeds of the two feet, and the speed of the hips, all seen from the character.[1] Each number is divided by its spread over the whole database, so that meters and meters per second can be compared, and may be multiplied by a weight that a designer sets.[1]

### The search

Two tables hold the data. One has the feature vector of each frame, and the other has the full pose. In normal play the index moves on by one frame at a time. Every few frames, or at once when the stick moves sharply, the program builds a query: the feet and hips come from the current frame, and the wished path comes from a spring that follows the stick.[1]

*One step of the controller, in pseudocode[1]*

```text
every frame:
  i = i + 1
  if timer ran out or the wish changed much:
    q = (feet and hips of frame i, wished path)
    best = the j with the smallest sum over k of (q[k] - X[j][k])^2
    if best != i:
      offset = pose shown now - pose[best]
      i = best
  show pose[i] + the fading offset
```

A plain loop over all frames is simple and quick on small sets. Holden and colleagues speed it up with boxes: for each group of 16 frames and of 64 frames they store the smallest and the largest value of each feature, and skip a group when even its nearest corner is farther than the best frame so far.[1] In a test of 2025 on a desktop processor, a search of about 101,000 poses took 0.22 ms on one core.[2]

## Cutting without a pop

### The offset that fades

A jump to another frame would show as a pop. The older cure plays both motions for a while and blends them, which costs the evaluation of two motions. David Bollo of The Coalition described another way for Gears of War 4 in 2017. The program cuts at once, remembers the difference between the old and the new pose and the speed of the old one, and adds a curve that starts from that difference and that speed and ends at zero.[3] The method became known as inertialization.

A curve of the third degree is the simplest that fits. For a difference `x0`, a difference of speeds `v0` and a length `T`, the four conditions (value and slope at both ends) leave one solution, written here with `u = t / T` between 0 and 1. Bollo's own curve has the fifth degree, which leaves room to control the first acceleration and so to prevent an overshoot.[3]

```text
c = v0 * T
offset(u) = (2*x0 + c)*u^3 - (3*x0 + 2*c)*u^2 + c*u + x0
```

For an angle, `x0` is the shortest turn from the new angle to the old one. In three dimensions it is the rotation between the two, taken as an axis and an angle, and only the angle fades.

### Costs and faults

On the Xbox One, the correction took about 12 microseconds for a character, against 30 for the usual blend, because the old motion no longer has to be evaluated.[3] The method needs only the last two poses that were shown. It therefore also works when the old motion has no future, for example after a hit or the loss of a limb.

The known fault is overshoot: if the old motion was moving away from the new pose, the offset first grows. Bollo sets the speed to zero when it points away from the target. A preprint of February 2026 proposes a filter instead, a low-pass filter that opens and closes with the speed of the joint and cannot pass its target. In its only test, one knee in one pair of clips, the older method had the smaller error of the two, and no costs were measured. (Preprint, not peer reviewed.)[4]

## Networks in place of the database

The 2020 paper replaced the tables with three small networks, a variant called learned motion matching. One rebuilds the full pose from the 27 features and 32 further numbers. One moves these numbers on by a frame, and one takes the place of the search.[1] For the walking set, memory fell from 52 to 5 megabytes, and for a bear with almost 700,000 frames from 996 to 7 megabytes. A frame took about 0.2 ms, twice the time of the plain method.[1] In a study with 34 people, most could not tell the two apart. Training took about 15 hours.[1]

The first network can also be used alone, as compression for the poses. The search then stays exact, and only the pose table shrinks.[1]

## Obstacles

In plain motion matching the character does not know what stands around it. A paper of December 2025 by Jose Luis Ponton and colleagues adds the shape of the body to each frame: three flat ellipses that hold the body 20, 40 and 60 frames later. While searching, a frame whose ellipses come too near to an obstacle gets a penalty that grows steeply with the overlap.[2] The character then turns its shoulders in a narrow gap or steps aside, with no recordings of gaps and no labels.[2]

The penalty depends on the place of the obstacle, so the boxes of the fast search no longer help. The authors instead test every eighth frame or fewer, skip more where the fit is bad, and look closely only around good ones. This took 0.80 ms on average against 9.5 ms for the full loop.[2] Bodies touched obstacles during 2% of the time instead of 30%, but the path followed the wish less closely, with an error of 0.14 m against 0.09 m.[2]

## Generative models

MotionBricks, presented by NVIDIA and others in ACM Transactions on Graphics in July 2026, makes new motion between key poses instead of finding old motion. It was trained on about 700 hours of recordings and has about 220 million parameters. The authors report a delay of 2 ms on an RTX 5090 graphics card and about 5 ms on the computer of a robot.[5] They compare it with other generative models but not with motion matching.[5]

## Limits

- **No recordings, no motion.** The method never blends toward a new motion; it needs a frame for each case. The networks keep this limit.[1]
- **The answer depends on weights.** The balance between quick response and smooth motion is set by hand.[2]
- **Obstacles are only avoided at the sampled times.** Between them a short contact is possible.[2]
- **Unusual bodies.** The recordings belong to one skeleton. A creature with other limbs needs its own set.

The search itself has no random part, so the same input gives the same frames, as long as ties are broken by the index and the sums are done in the same order on each machine.

## See also

- [[Procedural animation|Background/Procedural animation]]
- [[Learned controllers for simulated characters|Background/Learned controllers for simulated characters]]
- [[Springs and smoothing|Background/Springs and smoothing]]
- [[Timing of natural movement|Background/Timing of natural movement]]
- [[Floating-point determinism|Background/Floating-point determinism]]
- [[Skeletal animation|Background/Skeletal animation]]

## References

1. Holden, D.; Kanoun, O.; Perepichka, M.; et al. (2020). ["Learned Motion Matching"](https://doi.org/10.1145/3386569.3392440). *ACM Transactions on Graphics*. 39 (4): article 1. doi:10.1145/3386569.3392440. Authors' copy read.
2. Ponton, J. L.; Andrews, S.; Andujar, C.; et al. (2025). ["Environment-aware Motion Matching"](https://doi.org/10.1145/3763334). *ACM Transactions on Graphics*. 44 (6): article 232. doi:10.1145/3763334. Authors' copy read.
3. Bollo, D. (2017). ["High Performance Animation in Gears of War 4"](https://doi.org/10.1145/3084363.3085069). *SIGGRAPH '17 Talks*. doi:10.1145/3084363.3085069.
4. Lasagno, R. (2026). ["Half Pound Filter for Real-Time Animation Blending"](https://arxiv.org/abs/2602.21702). Preprint, not peer reviewed.
5. Wang, T.; Dionne, O.; De Ruyter, M.; et al. (2026). ["MotionBricks: Scalable Real-Time Motions with Modular Latent Generative Model and Smart Primitives"](https://doi.org/10.1145/3811334). *ACM Transactions on Graphics*. 45 (4). doi:10.1145/3811334. Authors' copy read.
