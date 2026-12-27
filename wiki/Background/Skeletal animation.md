# Skeletal animation

---

**Skeletal animation** is the usual way to move a character in 3D computer graphics. A tree of bones is hidden in the model, each point of the skin follows one or more bones, and the animation moves only the bones. One recorded or drawn motion of the bones is called a clip.

A game rarely plays one clip by itself. It blends clips by speed and direction, adds small motions on top, and uses a state machine to choose which group of clips may play next. The method works well for bodies that stay the same, because clips fit only a skeleton with the same bones in the same order. Its known faults are skin that collapses at a twisted joint and feet that slide over the ground.

**Contents**

- 1 Skeletons
- 2 Skinning
  - 2.1 Linear blending
  - 2.2 Dual quaternions
- 3 Blending clips
  - 3.1 Blend spaces
  - 3.2 Layers and additive motion
- 4 State machines
- 5 What moves the character
- 6 Feet
- 7 Corrections after the clip
- 8 See also
- 9 References

## Skeletons

A skeleton is a hierarchy of bones in which each bone moves along with its parent. Godot stores for each bone a rest pose, from which it starts, and a current pose.[1] In Unreal Engine the skeleton is a file of its own that several models can use, which lets them share their animations. To share, the bones need the same names in the same order. A second model may have extra bones, but the motion of a bone that a model does not have is simply left out.[2]

Bodies with other proportions or another build need a further step that carries the motion over, called retargeting.[2]

## Skinning

### Linear blending

Skinning is the step in which the skin follows the bones. In the common method, linear blend skinning, each point of the skin is moved by every bone that has a share in it, and the results are averaged by weight. Four bones for a point were the usual limit of graphics hardware when Ladislav Kavan and his co-authors studied the method in 2008.[3]

The average is fast but wrong for large turns. When a forearm twists by 180 degrees, the averaged points land on the joint, and the skin collapses to a single point like the end of a candy wrapper.[3]

### Dual quaternions

Kavan's group proposed to blend dual quaternions instead, pairs of four numbers that hold a turn and a move together. The result is always a rigid motion, so the skin does not collapse. It uses 8 numbers for each bone in place of 12, and models do not have to be changed for it. On a processor of the time, a model of 5,002 points took 5.07 milliseconds with the new method and 3.67 with the old one. The new method cannot stretch a bone without a second pass.[3]

## Blending clips

### Blend spaces

Blending two clips means mixing the pose of each bone. A blend space puts clips on a line or on a map, for example with the speed on one axis and the direction on the other. The game moves a point on that map, and the clips around the point are mixed. Godot connects the clips of a two-dimensional blend space by triangles, and the three corners of a triangle share the pose.[4]

Rune Skovbo Johansen showed in his thesis of 2009 that very few cycles of a walk and a run can be enough. His system lines the cycles up by the moments at which the feet stand and then adjusts the legs to the ground.[5]

### Layers and additive motion

Layers let a body do several things at once. In *Uncharted: Drake's Fortune* (2007), one layer moves the body, another breathes and another handles the face. An additive clip holds only the difference from a base pose, so that aiming can be added to any walk. According to Christian Gyrling, the game shipped with more than 60 deaths, 70 reactions to hits and 40 ways to go into cover. A normal fight blended nine clips for each character.[6]

## State machines

A state machine lists what the character can be doing, such as standing, running or falling, and which change from one state to another is allowed. Godot has three kinds of change. One switches at once, one switches at once but keeps the same place in the cycle, and one waits for the end of the clip. During the change, the two clips can fade into each other. The engine can also search a way through several states to a wanted one.[4]

In *Uncharted*, a state is centered on one action of the character and holds a small tree of blended clips. Values from the game, such as the angle of the motion, change that tree while it plays, so that a small correction needs no change of state.[6]

The number of states and links grows with the number of moves. Paul van Grinsven of Guerrilla listed very complex networks of animations among the problems of *Horizon Zero Dawn* (2017).[7] [[Motion matching|Background/Motion matching]] is one answer, since it searches a large set of recordings and needs no such network.

## What moves the character

There are two ways to join a clip to the motion through the world. The game can move the body and play a clip that fits, as if on a treadmill. Or the clip itself moves the body, which is called root motion: the root bone, from which all others hang, travels, and the character's collision shape follows it. Without this setting, a clip that travels makes the figure leave its collision shape and snap back at the end.[8]

Unreal's documentation warns that root motion costs some speed. While the character walks or falls, the engine ignores the up and down part of the motion, so that gravity and stairs still work.[8] In *Horizon Zero Dawn* the jump mixes both, with a path that is predicted by code and a height that comes from the clip.[7]

## Feet

When the clip and the motion do not agree, the feet slide. The fault is called foot skating. Lucas Kovar, John Schreiner and Michael Gleicher described a repair for recorded motion that keeps each planted foot exactly in place. It lets the legs get slightly longer or shorter, because perfectly stiff bones would make the knee jump when the leg is nearly straight.[9]

## Corrections after the clip

Many games change the pose after the clip has played. In Godot such steps are nodes that run after the animation and can bend a leg toward a target or add physics to the bones.[10] Van Grinsven described a leg solved from the ankle over the knee to the hip, with the pelvis moved as well when a foot cannot reach.[7] [[Procedural animation|Background/Procedural animation]] covers these methods.

Johansen's system works for a body with any number of legs, but one character cannot go from four legs to two while it plays.[5]

## See also

- [[Third-person character movement|Background/Third-person character movement]]
- [[Responsiveness of game controls|Background/Responsiveness of game controls]]
- [[Active ragdolls|Background/Active ragdolls]]
- [[Gaits for a body with missing limbs|Background/Gaits for a body with missing limbs]]

## References

1. ["Skeleton3D"](https://docs.godotengine.org/en/stable/classes/class_skeleton3d.html). *Godot Engine documentation*. Retrieved December 27, 2026.
2. ["Skeletons in Unreal Engine"](https://dev.epicgames.com/documentation/en-us/unreal-engine/skeletons-in-unreal-engine). *Unreal Engine documentation*. Retrieved December 27, 2026.
3. Kavan, L.; Collins, S.; Žára, J.; et al. (2008). ["Geometric Skinning with Approximate Dual Quaternion Blending"](https://users.cs.utah.edu/~ladislav/kavan08geometric/kavan08geometric.pdf). *ACM Transactions on Graphics*. Retrieved December 27, 2026.
4. ["Using AnimationTree"](https://docs.godotengine.org/en/stable/tutorials/animation/animation_tree.html). *Godot Engine documentation*. Retrieved December 27, 2026.
5. Johansen, Rune Skovbo (2009). ["Automated Semi-Procedural Animation for Character Locomotion"](https://runevision.com/thesis/rune_skovbo_johansen_thesis.pdf). *Aarhus University*. Retrieved December 27, 2026.
6. Gyrling, Christian. ["Creating a Character in Uncharted: Drake's Fortune"](https://www.slideshare.net/slideshow/creating-a-character-in-uncharted-drakes-fortune/6925737). *Naughty Dog, slides*. Retrieved December 27, 2026.
7. van Grinsven, Paul (2017). ["Player Traversal Mechanics in the Vast World of Horizon Zero Dawn"](https://www.slideshare.net/slideshow/player-traversal-mechanics-in-the-vast-world-of-horizon-zero-dawn/72897525). *Guerrilla, slides from GDC 2017*. Retrieved December 27, 2026.
8. ["Root Motion in Unreal Engine"](https://dev.epicgames.com/documentation/en-us/unreal-engine/root-motion-in-unreal-engine). *Unreal Engine documentation*. Retrieved December 27, 2026.
9. Kovar, Lucas; Schreiner, John; Gleicher, Michael. ["Footskate Cleanup for Motion Capture Editing"](https://research.cs.wisc.edu/graphics/Gallery/kovar.vol/Cleanup). *University of Wisconsin–Madison*. Retrieved December 27, 2026.
10. ["SkeletonModifier3D"](https://docs.godotengine.org/en/stable/classes/class_skeletonmodifier3d.html). *Godot Engine documentation*. Retrieved December 27, 2026.
