# Rope simulation

---

In game physics, **rope simulation** is the set of methods that make a rope, a cable or a chain hold, hang, swing and bend in a virtual world. A program can treat the rope as one maximum distance between two ends, as a chain of many points, or as a chain of solid bodies. The first way is exact and almost free but has no shape. The others have a shape, but they stretch when something heavy hangs on a light rope.

A rope that has to go around a corner gets bend points: when the straight line to the character meets an obstacle, the rope is held there as well. Naughty Dog went further for *Uncharted 4* and *The Last of Us Part II*, with ropes that bend and wrap around the solid parts of a level.

**Contents**

- 1 One distance
  - 1.1 The constraint
  - 1.2 Slack, reeling and stretch
- 2 A chain of points
  - 2.1 Stretching
  - 2.2 Long range attachments
  - 2.3 Smaller steps
- 3 Ropes in physics engines
- 4 Corners
- 5 Ropes that lie in the world
- 6 See also
- 7 References

## One distance

### The constraint

Jamie Fristrom, who built the swing of *Spider-Man 2* (2004), described its core in 2013. In each step the program first moves the character by its velocity. If the new place is farther from the anchor than the rope is long, the character is pulled back to the length of the rope. The velocity is then set from the distance that the character really moved in that step. The pendulum follows from this rule alone. The character slides along the inside of a sphere around the anchor, in the same way as it slides along a wall.[1]

With the methods of [[Verlet and position-based dynamics|Background/Verlet and position-based dynamics]] the last step comes for free, because they always read the velocity from the last two places.[1] The physics engine Jolt has a similar part ready, a distance constraint that joins two bodies as if with a stick.[2]

Fristrom warned that in rare cases such a rule can snap the character to a far place, and the speed then becomes enormous. He checked the speed and cut it when it was too high, and called that a hack.[1]

### Slack, reeling and stretch

A rope only pulls and never pushes, so the rule does nothing while the character is nearer than its length. To take up the slack, the length can shrink as the character gets closer to the anchor. A rope that seems to stretch needs two lengths: the one that is wanted, and one that quickly follows it.[1]

A tutorial by Sean Duffy for the Unity engine builds a hook in 2D from the engine's own distance joint. The joint holds the player at the distance that it had when the hook landed. Making that distance shorter or longer lets the player climb up or down the rope.[3]

## A chain of points

### Stretching

A chain gives the rope a shape. Its points move freely, and a solver then corrects the distance between each pair of neighbors, many times in a step. Each correction reaches only the next point, so a chain that is corrected too few times stretches. Tae-Yong Kim, Nuttapong Chentanez and Matthias Müller of NVIDIA described this fault for clothing in games in 2012: with few passes the cloth stretches, and with more of them it loses its folds.[4]

### Long range attachments

Their cure is a second rule. A point of a rope can never be farther from the place where the rope is tied than the length of rope between them. So the program stores this length for each point and moves a point that is too far away straight back onto a sphere of that radius. The pull of the attachment then reaches all points in one step. The rule works in one direction only and leaves slack parts alone. In the authors' tests it took less than 2 percent of the time of the simulation. It is meant for cloth that is attached to something, and does nothing for a loose piece.[4]

### Smaller steps

Miles Macklin and others compared two ways to spend the same work in 2019. One step with many passes of the solver did worse than the same number of small steps with one pass each. The small steps left less error in the constraints and damped the motion less.[5]

## Ropes in physics engines

In an engine of rigid bodies, a rope can be a row of capsules with a joint between each pair. The same limit holds there. The documentation of Rapier says that each pass of its solver brings the joints closer to their goal, at a price in time.[6] [[Ragdoll joints and solver stability|Background/Ragdoll joints and solver stability]] covers why a heavy body at the end of light ones is the worst case.

Jolt offers other parts as well. A pulley constraint joins two bodies through two fixed points, as if a rope ran over them.[2] Its soft bodies can use long range attachments. A later version added Cosserat rods, sticks that also know which way they are turned, and a simulation of hair in strands on the graphics card, which its author marked as work in progress.[7]

## Corners

A straight rope passes through the edge of a rock. Fristrom's method casts a ray along the rope in each frame. When it hits something, the program makes a new anchor at that place, and the character swings around it with the rest of the rope. *Spider-Man 2* did this only when the hit was at a middle distance. A web that met a corner close to the hero broke, and one that met a corner far away simply went through. He added that the simple rule looks wrong when the hero swings back and the rope is not sticky.[1]

Duffy's tutorial takes the bends off again. For each bend the program remembers on which side of it the player was. When the player crosses to the other side, the last bend is removed and its rope is added to the free part.[8]

## Ropes that lie in the world

For *Uncharted 4*, Naughty Dog needed a grappling rope and the cable of a winch on a jeep that bend and wrap around the solid parts of a level. For *The Last of Us Part II* it extended the system to puzzles, in which the player throws out up to 14 meters (46 ft) of rope and picks it up again at any place. Jaroslav Sinecky described the system at the Game Developers Conference of 2021. It joins a soft body simulation with a separate method for a tight rope that wraps around things.[9] Maksym Zhuravlov, a technical animator at the studio, said that he and two colleagues spent three months on the ropes of the second game.[10]

## See also

- [[Swinging and grappling in games|Background/Swinging and grappling in games]]
- [[Cloth, thread and seams|Background/Cloth, thread and seams]]
- [[Jolt Physics in Godot|Background/Jolt Physics in Godot]]
- [[Fixed timesteps|Background/Fixed timesteps]]

## References

1. Fristrom, Jamie (June 5, 2013). ["Swinging Physics for Player Movement (As Seen in Spider-Man 2 and Energy Hook)"](https://code.tutsplus.com/swinging-physics-for-player-movement-as-seen-in-spider-man-2-and-energy-hook--gamedev-8782t). *Envato Tuts+*. Retrieved December 27, 2026.
2. Rouwe, Jorrit. ["Architecture of Jolt Physics"](https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md). *Jolt Physics*. GitHub. Retrieved December 27, 2026.
3. Duffy, Sean (October 20, 2017). ["Make a 2D Grappling Hook Game in Unity – Part 1"](https://www.kodeco.com/348-make-a-2d-grappling-hook-game-in-unity-part-1). *Kodeco*. Retrieved December 27, 2026.
4. Kim, T.-Y.; Chentanez, N.; Müller-Fischer, M. (2012). ["Long Range Attachments: A Method to Simulate Inextensible Clothing in Computer Games"](https://matthias-research.github.io/pages/publications/sca2012cloth.pdf). *Eurographics/ACM SIGGRAPH Symposium on Computer Animation*. Retrieved December 27, 2026.
5. Macklin, M.; Storey, K.; Lu, M.; et al. (2019). ["Small Steps in Physics Simulation"](https://diglib.eg.org/handle/10.1145/3309486-3340247). *Eurographics/ACM SIGGRAPH Symposium on Computer Animation*. doi:10.1145/3309486.3340247.
6. ["Integration parameters"](https://rapier.rs/docs/user_guides/rust/integration_parameters/). *Rapier*. Retrieved December 27, 2026.
7. Rouwe, Jorrit. ["Release notes"](https://github.com/jrouwe/JoltPhysics/blob/master/Docs/ReleaseNotes.md). *Jolt Physics*. GitHub. Retrieved December 27, 2026.
8. Duffy, Sean (November 10, 2017). ["Make a 2D Grappling Hook Game in Unity – Part 2"](https://www.kodeco.com/312-make-a-2d-grappling-hook-game-in-unity-part-2). *Kodeco*. Retrieved December 27, 2026.
9. Sinecky, Jaroslav (2021). ["Rope Simulation in 'Uncharted 4' and 'The Last of Us 2'"](https://www.gdcvault.com/play/1027351). *GDC Vault*. Retrieved December 27, 2026.
10. Paez, Danny (June 27, 2020). ["'Last of Us 2' should have used its best mechanic in a totally different way"](https://inverse.com/gaming/last-of-us-2-aquarium-rope-puzzle-swing-seraphites-physics). *Inverse*. Retrieved December 27, 2026.
