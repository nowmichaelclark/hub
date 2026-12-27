# Responsiveness of game controls

---

In video games, **responsiveness** is how quickly and how fully a character answers the player's input. It depends on delays in the machine, but also on choices in the design: how long a move winds up, how fast the character reaches full speed, and whether an animation may finish before the next command counts.

Realistic motion takes time, because a real body has to shift its weight before it turns or jumps. Designers therefore trade believable motion against quick answers. In a series of experiments by Aline Normoyle, Sophie Jörg and their colleagues, players did worse and felt less satisfied with a slow character, even when many of them did not notice the delay itself.

**Contents**

- 1 Sources of delay
- 2 Experiments
  - 2.1 A hidden delay
  - 2.2 How much delay is too much
  - 2.3 Quick against natural
  - 2.4 Finding one's way
- 3 Methods
  - 3.1 Weight after the action
  - 3.2 Input before animation
  - 3.3 Leaving a clip early
- 4 Slow on purpose
- 5 See also
- 6 References

## Sources of delay

Jonathan Cooper's book on game animation describes the conflict from the animator's side. An anticipation, the small move before the real one, prepares the eye and gives weight. With too little of it, a punch looks light. With too much, the character feels slow, and the player loses the sense of acting. Designers and animators often disagree about the right amount.[1]

The speed of the character is a second source. When speed can only grow and shrink by a fixed acceleration, a turn to the other side takes time, and the control feels limp. Yoann Pignole also warned of the opposite fault, a rigid control: if a clip has to play to its end, it blocks what the player wants to do next.[2]

## Experiments

### A hidden delay

In a study from 2012, 18 people played a small 3D game. For half of them, each command waited for about 150 milliseconds. These players found the character harder to control and were less satisfied. They needed 106 seconds for the tutorial against 68 for the others, and they lost more health. Their enjoyment of the game did not clearly differ.[3]

### How much delay is too much

A larger study followed in 2014, with 89 people and constant delays from 0 to 500 milliseconds. All ten players with no delay finished a hard level of jumps. With 500 milliseconds only two of ten did. Players seldom noticed the delay as such: four of nine did so at 300 milliseconds. Many blamed the controls instead. A delay that varied at random was noticed far more often than a constant one.[4]

### Quick against natural

The same group then compared controllers that differed in their animation. One moved the figure in a single stiff pose, one switched between clips at once, one blended them over about 0.3 seconds, and one used recorded turns that kept the character from turning tightly. An online survey rated the stiff pose the least natural and the recorded turns the most natural. But players needed longer to reach the goal with the most natural one, and in one part of the study they were most satisfied with their own play with the least natural one. The authors concluded that a quick answer should always come before natural motion.[5]

### Finding one's way

Shengmei Liu and Mark Claypool tested 30 people in 2022 in a game of hide-and-seek seen from the character's eyes. The score fell by about 4.4 points in 100 for each added 100 milliseconds, and the players' rating of the experience by about half a point out of five. It did not matter whether the delay came from the player's own machine or from the network.[6]

## Methods

### Weight after the action

One way out is to put the weight behind the move. The action starts at full speed, and the recovery after it, called follow-through, shows how heavy it was. The recovery must not hold the player for too long either. Cooper's book suggests a marked frame at which control returns: the clip then plays on to its end only if the player does nothing new.[1]

### Input before animation

Pignole advised giving the player's input full priority, even when it cuts an animation short. For turns, he added an extra acceleration that works only against the present motion. He also stretched the rules around a jump, with a short time to jump after leaving a ledge and a command that is remembered just before landing.[2] [[Platformer controllers|Background/Platformer controllers]] covers such help in more detail.

### Leaving a clip early

*Horizon Zero Dawn* (2017) let the player leave many clips before their end, and Paul van Grinsven of Guerrilla said that this made the heroine more responsive. He counted the balance between snappy and realistic motion among the open problems after the project.[7]

## Slow on purpose

A slow answer can also be the point. Miyamoto defended the pace of *Super Mario 64* against critics who called an early version slippery, and tied it to a wish to change the culture of games.[8] In Cooper's book, the attacks of enemies get a longer anticipation so that the player can read them, and strong attacks of the player get one as the price of their strength.[1]

Hiroaki Yoshiike, lead level designer of *Death Stranding 2* (2025), described both wishes in one game. Fights need controls that answer, while the load on the hero's back has to sway as a real one would, and the team kept adjusting the two against each other.[9]

## See also

- [[Third-person character movement|Background/Third-person character movement]]
- [[Skeletal animation|Background/Skeletal animation]]
- [[Game feel and juice|Background/Game feel and juice]]
- [[Motion matching|Background/Motion matching]]
- [[Gamepad-first controls|Background/Gamepad-first controls]]

## References

1. ["The 12 principles of animation in video games"](https://www.gamedeveloper.com/production/the-12-principles-of-animation-in-video-games). Adapted from Jonathan Cooper's *Game Anim: Video Game Animation Explained*. *Game Developer*. May 13, 2019. Retrieved December 27, 2026.
2. Pignole, Yoann (January 3, 2014). ["Platformer controls: how to avoid limpness and rigidity feelings"](https://gamedeveloper.com/design/platformer-controls-how-to-avoid-limpness-and-rigidity-feelings). *Game Developer*. Retrieved December 27, 2026.
3. Jörg, S.; Normoyle, A.; Safonova, A. (2012). ["How Responsiveness Affects Players' Perception in Digital Games"](https://core.ac.uk/download/76389207.pdf). *Proceedings of the ACM Symposium on Applied Perception*. pp. 33–38. doi:10.1145/2338676.2338683.
4. Normoyle, A.; Guerrero, G.; Jörg, S. (2014). ["Player Perception of Delays and Jitter in Character Responsiveness"](https://core.ac.uk/download/76389185.pdf). *Proceedings of the ACM Symposium on Applied Perception*. pp. 117–124. doi:10.1145/2628257.2628263.
5. Normoyle, A.; Jörg, S. (2014). ["Trade-Offs Between Responsiveness and Naturalness for Player Characters"](https://core.ac.uk/download/76389183.pdf). *Proceedings of the Seventh International Conference on Motion in Games*. pp. 61–70. doi:10.1145/2668064.2668087.
6. Liu, S.; Claypool, M. (2022). ["The Impact of Latency on Navigation in a First-Person Perspective Game"](https://web.cs.wpi.edu/~claypool/papers/nav-chi-22/paper.pdf). *CHI Conference on Human Factors in Computing Systems*. doi:10.1145/3491102.3517660.
7. van Grinsven, Paul (2017). ["Player Traversal Mechanics in the Vast World of Horizon Zero Dawn"](https://www.slideshare.net/slideshow/player-traversal-mechanics-in-the-vast-world-of-horizon-zero-dawn/72897525). *Guerrilla, slides from GDC 2017*. Retrieved December 27, 2026.
8. Gerardi, Matt (September 23, 2016). ["How and why Super Mario 64 changed gaming culture"](https://avclub.com/how-and-why-super-mario-64-changed-gaming-culture-1798252181). *The A.V. Club*. Retrieved December 27, 2026.
9. ["Kojima Productions developers answer the secrets of Death Stranding 2" (in Japanese)](https://game.watch.impress.co.jp/docs/interview/2011364.html). *GAME Watch*. May 8, 2025. Retrieved December 27, 2026.
