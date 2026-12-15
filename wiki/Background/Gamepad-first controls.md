# Gamepad-first controls

---

**Gamepad-first controls** are control schemes designed for a game controller from the start, rather than adapted from a mouse and keyboard. A gamepad gives the player two analog sticks, a directional pad, face and shoulder buttons, analog triggers and rumble motors, and a gamepad-first design has to make every part of the game, menus included, work with only these. The main topics are dead zones and response curves for the sticks, a clear and consistent use of buttons, menus that the player moves through with the sticks or the D-pad, context actions that reduce the number of buttons the player must learn, and rumble as feedback.

**Contents**

- 1 Sticks, dead zones and response curves
- 2 Buttons, menus and glyphs
- 3 Context actions
- 4 Rumble
- 5 See also
- 6 References

## Sticks, dead zones and response curves

An analog stick does not always return exactly to its center when the player lets go, so a game that reads its raw value can make a character drift. Microsoft's guide to XInput, the controller interface for Windows, gives suggested dead zones of 7849 for the left stick and 8689 for the right stick, below which input should count as zero, and a threshold of 30 for the analog triggers.[1] It warns that some controllers are more sensitive than others, so the dead zone can vary from one unit to the next, and it recommends testing with several controllers.[1]

The guide recommends a radial dead zone, which compares the length of the stick's two-dimensional vector with the limit, instead of testing each axis on its own.[1] It clips that length at its maximum of 32767 and rescales what is left above the dead zone to a range from zero to one.[1] A game can then apply a non-linear curve to that value. For driving games, the guide suggests cubing it, which gives more precision at low values, because players tend either to push softly for small movements or to push all the way for a fast response.[1]

Unity's Input System offers the same two choices as processors that the developer adds to an input. The Axis Deadzone processor works on one axis: values smaller than its minimum become zero, and values larger than its maximum become one or minus one.[2] The Stick Deadzone processor works on the vector's length instead, so any input shorter than the minimum becomes zero, and any input longer than the maximum is normalized to a length of one.[2] The maximum lets a control that does not reach its full travel still give its full value.[2]

## Buttons, menus and glyphs

Apple's guidelines for game controls ask that, outside of play, the buttons control the interface in the way that players know from the platform. A activates a control and B cancels an action or goes back to the previous screen, the shoulder buttons move left or right to another screen or section, the sticks and the D-pad move the selection, the Menu button opens settings or pauses the game, and the Home button is reserved for the system.[3]

The colors and symbols on real controllers differ, so the guidelines ask games to use the labels of the connected controller, and of the one that the player is using when several are connected.[3] They prefer symbols to written names of buttons, which helps players who are new to controllers.[3] They also ask that a game keep a fallback to the platform's default input, such as touch or a mouse, because not every player has a controller.[3]

## Context actions

A context action is one control whose effect depends on the situation, so the player has fewer buttons to learn. Apple's guidelines give this advice for touch controls: combine related actions, such as walking and sprinting, into one control, and avoid mechanics that need several buttons at once or in a sequence.[3] The Legend of Zelda: Breath of the Wild lets the player climb or glide almost anywhere. At the Game Developers Conference in 2017, Hidemaro Fujibayashi, Satoru Takizawa and Takuhiro Dohta of Nintendo described how the game turned walls and mountains from barriers into opportunities for the player's freedom.[4]

The developers also described an idea that they cut. Art director Takizawa said that until about halfway through development, a player who was low on stamina while climbing could stab a weapon into the wall and rest there.[5] Shigeru Miyamoto objected, saying, "You can't stand on the tip of a sword. This is strange." The team also found that a sword is hard to stab into large rocks, and a version that allowed it only in cracks would have been too limited, so Fujibayashi dropped the feature.[5]

## Rumble

Rumble, or force feedback, is the shaking of the controller by small motors. An XInput controller has two motors: the left one makes low-frequency rumble and the right one makes high-frequency rumble, and a game sets the speed of each from 0 to 65535.[1] The guide notes that the two motors give different effects, so they do not always need to be set to the same speed.[1]

## See also

- [[Third-person cameras|Background/Third-person cameras]]
- [[Platformer controllers|Background/Platformer controllers]]
- [[Game feel and juice|Background/Game feel and juice]]
- [[Screens, scaling and notches|Background/Screens, scaling and notches]]

## References

1. ["Getting Started With XInput in Windows applications"](https://learn.microsoft.com/en-us/windows/win32/xinput/getting-started-with-xinput). *Microsoft Learn*. Microsoft. Retrieved December 15, 2026.
2. ["Processors"](https://docs.unity3d.com/Packages/com.unity.inputsystem@1.8/manual/Processors.html). *Input System* (1.8). Unity Technologies. Retrieved December 15, 2026.
3. ["Game controls"](https://developer.apple.com/design/human-interface-guidelines/game-controls). *Human Interface Guidelines*. Apple. Retrieved December 15, 2026.
4. Fingas, Jon (March 12, 2017). ["'Breath of the Wild' creators explain how they bucked tradition"](https://www.engadget.com/2017/03/12/breath-of-the-wild-gdc-talk/). *Engadget*. Retrieved December 15, 2026.
5. Brown, Peter (April 5, 2017). ["New Tales From The Making Of Zelda: Breath Of The Wild"](https://www.gamespot.com/articles/new-tales-from-the-making-of-zelda-breath-of-the-w/1100-6449174/). *GameSpot*. Retrieved December 15, 2026.
