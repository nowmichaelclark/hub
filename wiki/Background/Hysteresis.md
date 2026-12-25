# Hysteresis

---

In control and in computing, **hysteresis** is the property of a system whose output depends on its past as well as on its present input. The most common use in games is a switch with two limits instead of one. The state turns on when a value rises above the higher limit, and it turns off only when the value falls below the lower one. Between the two limits the state stays as it was.

A switch with a single limit has a fault that is easy to miss in a test. A value that stays close to the limit, and moves a little, crosses it again and again. In a game this shows as a character that starts and stops swimming at each step along a bank, a detail level that flickers, or an effect that turns on and off many times in a minute. Two limits, a waiting time, or a smoother input each remove the fault, at the price of a later or less exact reaction.

**Contents**

- 1 Origin of the term
- 2 Two limits
- 3 Waiting times
- 4 Smoother inputs
- 5 Uses in games
  - 5.1 Levels of detail
  - 5.2 Decisions of characters
  - 5.3 Cameras
- 6 Finding a flicker
- 7 See also
- 8 References

## Origin of the term

The word comes from a Greek verb that means to be late or to fall short. Merriam-Webster dates its first use in English to 1882. In magnetism it names the lag of a material's magnetization behind the force that changes it.[1]

In electronics, the classic switch with two limits is the Schmitt trigger. An article by the chip maker Nexperia says that Otto Schmitt invented it in 1937 and first called it the thermionic trigger. It turns a noisy signal into a clean one, and it also removes the noise that a mechanical switch makes when its contacts bounce.[2]

## Two limits

A reference design by Texas Instruments explains the need for the second limit. An electronic comparator with one threshold changes its output each time that the input crosses it, so noise near the threshold causes several changes instead of one. With two thresholds, the input has to rise above the upper one for the first change and fall below the lower one for the change back. The gap between them must be wider than the noise, or the output still switches several times. The example circuit in the design uses 2.7 volts and 2.3 volts.[3]

In a program, the state itself chooses the limit. In one possible rule, a character that walks begins to swim when the water is deeper than 0.25 meters, and a character that swims begins to walk when it is shallower than 0.22 meters. The rule needs the old state as an input, so it cannot be written as a function of the depth alone.

The width of the gap has to match the size of the jumps in the input. If the depth of the water changes by 0.3 meters from one place to the next, because it is read from a coarse grid, a gap of 0.03 meters has little effect. The fault then lies in the input and not in the switch.

## Waiting times

The second method uses time. A change happens only when its condition has held for a set time without a break, or a new state must last for a minimum time before the next change. The method suits values that jump far but only for a moment, where no gap would be wide enough.

The two directions can have different times. An effect that saves work, such as hiding the ground while the camera is deep in a cave, can wait for half a second before it starts and stop at once. A late start only costs a little speed, but a late stop would show a hole in the picture.

## Smoother inputs

A state can also flicker because its input has steps that the player cannot see. The height of a river that is stored once per meter jumps when a character passes from one sample to the next. Blending between the samples removes the jumps, and the switch then works with a small gap. [[Height queries on terrain|Background/Height queries on terrain]] describes the same steps in the ground.

Averaging over time has a similar effect, but it adds a delay to every change, as [[Springs and smoothing|Background/Springs and smoothing]] describes. Two limits add no such delay: a value that crosses the whole gap at once changes the state at once.

## Uses in games

### Levels of detail

Games draw distant objects with simpler shapes, and the switch between two shapes can flicker when the camera stands near the limit. Course slides by David Luebke of the University of Virginia list hysteresis among the factors in choosing a level, with the state of the frame before as an input that avoids flicker.[4]

Godot has this built in. Each visible object can have a range of distances with a margin at both ends. With the fade mode off, the margin acts as a hysteresis distance, and the object changes its state only after it has passed the limit by that amount. The margin is zero by default. In the Mobile and Compatibility renderers, the two fade modes do not fade, and they behave like the off setting with hysteresis disabled.[5] A fade setting that was chosen for the Forward+ renderer thus brings the flicker back in the other two.

### Decisions of characters

Computer-controlled characters that choose the best action in each frame can swing between two actions of nearly equal worth. David Graham describes this in Game AI Pro and gives several cures. The current action can get extra weight, so that another one must be clearly better. The extra weight can be very high for a while after each decision and then fall. The character can also wait with a new decision until the current action has ended, as in The Sims Medieval, where a character chose again only when its list of actions was empty.[6]

### Cameras

Unity's Cinemachine package chooses among several cameras by the quality of their view. It has both kinds of waiting time. One setting waits for a number of seconds before a new camera becomes active, and another keeps each camera active for a minimum time unless a camera of higher priority takes over.[7]

## Finding a flicker

A log of state changes finds the fault without a picture. Each change is written with its time, its place and the value that caused it. Many changes of the same state in a short time or a small area point to a flicker, and the logged values show whether the input moved by a little or jumped. An automatic test can walk along a line where the value stays near the limit and count the changes, which should be one or two.

## See also

- [[Automated testing of 3D games|Background/Automated testing of 3D games]]
- [[Third-person cameras|Background/Third-person cameras]]
- [[AI for many simple agents|Background/AI for many simple agents]]
- [[Geometry clipmaps|Background/Geometry clipmaps]]
- [[Godot's Mobile renderer and draw calls|Background/Godot's Mobile renderer and draw calls]]
- [[Springs and smoothing|Background/Springs and smoothing]]

## References

1. ["Hysteresis"](https://www.merriam-webster.com/dictionary/hysteresis). *Merriam-Webster*. Retrieved December 26, 2026.
2. Nexperia (July 22, 2017). ["An Introduction to Schmitt Triggers"](https://www.allaboutcircuits.com/industry-articles/an-introduction-to-schmitt-triggers-otto-schmitt/). *All About Circuits*. Retrieved December 26, 2026.
3. Kay, Art; Claycomb, Timothy (June 2014). ["Comparator with Hysteresis Reference Design"](https://ti.com/lit/tidu020). Texas Instruments. Retrieved December 26, 2026.
4. Luebke, David. ["Level of Detail: A Brief Overview"](https://courses.cs.duke.edu/spring15/compsci344/classwork/10_terrain/LOD.pdf). University of Virginia; copy at Duke University. Retrieved December 26, 2026.
5. ["GeometryInstance3D.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/GeometryInstance3D.xml). *Godot* class reference source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
6. Graham, David. ["An Introduction to Utility Theory"](http://www.gameaipro.com/GameAIPro/GameAIPro_Chapter09_An_Introduction_to_Utility_Theory.pdf). *Game AI Pro*. Retrieved December 26, 2026.
7. ["Cinemachine Clear Shot Camera"](https://docs.unity3d.com/Packages/com.unity.cinemachine@3.1/manual/CinemachineClearShot.html). *Cinemachine* (3.1). Unity Technologies. Retrieved December 26, 2026.
