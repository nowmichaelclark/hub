# Getting up after a fall

---

**Getting up after a fall** is the movement from lying on the ground back to a stable upright posture. In animals and robots it is often called self-righting. For a simulated character it is a hard problem, because a fall can end in any pose, and the body has to pass through several unstable positions before it can stand. Studies of people, insects and robots describe a small set of ways to do it: pushing up through a sitting or crawling position, rolling over first, or using the limbs and the shape of the body to tip over.

In games, a character that falls under physics usually returns to animation in one of two ways. The game can store the pose in which the body came to rest and blend from it into a prepared movement, or a controller can drive the simulated body back to its feet. Research on physics-based characters has shown that such a controller can be learned, and that the motions it finds depend on the strength of the character. The time spent on the ground also matters for play, since the player has no control until the character stands.

**Contents**

- 1 How people rise
- 2 Self-righting in animals and robots
- 3 Returning from a ragdoll to animation
- 4 Characters that learn to get up
- 5 Falls in play
- 6 See also
- 7 References

## How people rise

Neil Alexander and colleagues at the University of Michigan timed people as they rose from the floor. In a study from 1997, young adults needed about 1.4 to 2.6 seconds without support, and healthy older adults with a mean age of 73 needed about twice as long. Starting on all fours was fastest for every group and could cut the time by up to half compared with lying on the back.[1]

A second study by the same group, from 2000, looked at the positions that people pass through. Young adults used about two positions on the way, mostly sitting and then crouching. Older women in supported housing who could still rise by themselves needed about 17 seconds and more than three positions. They chose ones that keep both hands and feet on the floor, such as all fours and a "bear walk" with straight legs.[2] A weaker body thus takes more steps, each of them more stable.

## Self-righting in animals and robots

A 2024 review by Chen Li of Johns Hopkins University sorts the methods of animals into a few groups. They push with legs, wings, tails or the head and neck, change the shape of the body, rely on a body shape and a center of mass that make it tip back, or jump by releasing stored energy. Many species combine several.[3] The review stresses that righting on the ground is strenuous and often takes several attempts.[3]

The discoid cockroach shows why. It opens its wings against the ground, which lifts the body, but the push alone does not turn it over. Flailing legs add the sideways motion that finally makes it roll.[3] In 2017, Li and colleagues built a small robot with a rounded shell that opens in two halves like wings. Opening them wider and faster made success more likely and shortened the time, and when the opening was small, opening the two sides unequally helped.[4] The robot succeeds by using its speed to get over a barrier of energy that a slow push would not pass.[4]

## Returning from a ragdoll to animation

A ragdoll is a body moved only by physics, as described in [[Ragdolls and dismemberment in 3D|Background/Ragdolls and dismemberment in 3D]]. When it comes to rest, its pose does not match the first frame of any prepared movement. Unreal Engine has a function called pose snapshot for this case. It records the position of every bone at that moment, and the animation system then blends smoothly from the stored pose into a getting-up animation and on to normal movement.[5]

Developers commonly prepare more than one movement. A recipe in the *Unity 5.x Animation Cookbook* asks for two clips, one that starts face down and one that starts face up, in addition to a standing animation.[6]

## Characters that learn to get up

A character can also rise by its own simulated strength. In 2022, Tianxin Tao, Matthew Wilson, Ruiyu Gou and Michiel van de Panne of the University of British Columbia presented a method that learns this without recorded human motion. Each attempt starts with a limp fall in a random pose. When the character was given a normal level of strength from the start, it often never found a way to stand. The researchers therefore began with a very strong character and lowered its strength step by step.[7] A last stage slows the motion to as little as a fifth of its speed, and the result can be paused at many points without falling.[7]

Different training runs found different styles. Some characters always turned to lie face down first, and others used one way from the back and another from the front.[7] The method also worked for a character with an arm and a leg in a cast and for one with a missing arm.[7]

Researchers have since brought similar methods to humanoid robots. A team from the University of Illinois Urbana-Champaign and Simon Fraser University trained a robot in two stages, first to discover a motion and then to perform a slowed version of it under strict limits. The robot could rise from its back and from its front, which it did by rolling over first, on surfaces that included snow and a grassy slope.[8]

## Falls in play

In *Fall Guys*, falling over is the center of the comedy. The creative director, Jeff Tanton, called it the characters' superpower, and the lead designer, Joe Walsh, said that the comedy is lost when the character stops being like a ragdoll.[9] Early versions fell far more often, and the team cut this back because the game was too competitive to have a character that the player cannot trust.[10] The bodies look padded, as if in vinyl, so that a fall never seems to hurt, and the artist Rob Jackson compared the characters to children who fall over and jump up laughing.[10]

The same tension appears in other games with physics-driven bodies, where the loss of control has to be short or funny enough to accept. It is discussed in [[Fairness in physics games|Background/Fairness in physics games]].

## See also

- [[Active ragdolls|Background/Active ragdolls]]
- [[Gaits for a body with missing limbs|Background/Gaits for a body with missing limbs]]
- [[Procedural animation|Background/Procedural animation]]
- [[Failure and respawning in games|Background/Failure and respawning in games]]

## References

1. Alexander, N. B.; Ulbrich, J.; Raheja, A.; et al. (1997). ["Rising from the Floor in Older Adults"](https://deepblue.lib.umich.edu/bitstream/2027.42/111267/1/j.1532-5415.1997.tb03088.x.pdf). *Journal of the American Geriatrics Society*. 45 (5): 564–569.
2. Ulbrich, J.; Raheja, A.; Alexander, N. B. (2000). ["Body Positions Used by Healthy and Frail Older Adults to Rise from the Floor"](https://deepblue.lib.umich.edu/bitstream/2027.42/111270/1/j.1532-5415.2000.tb03874.x.pdf). *Journal of the American Geriatrics Society*. 48 (12): 1626–1632.
3. Li, C. (2024). ["Recent Progress in the Physical Principles of Dynamic Ground Self-Righting"](https://li.me.jhu.edu/wp-content/uploads/2024-ICB.pdf). *Integrative and Comparative Biology*. 64 (3): 674–693. doi:10.1093/icb/icae124.
4. Li, C.; Kessens, C. C.; Fearing, R. S.; et al. (2017). ["Mechanical principles of dynamic terrestrial self-righting using wings"](https://li.me.jhu.edu/wp-content/uploads/2017-AR.pdf). *Advanced Robotics*. doi:10.1080/01691864.2017.1372213.
5. ["Animation Pose Snapshot in Unreal Engine"](https://dev.epicgames.com/documentation/unreal-engine/animation-pose-snapshot-in-unreal-engine). *Epic Developer Community*. Epic Games. Retrieved December 25, 2026.
6. ["Getting up from a ragdoll"](https://subscription.packtpub.com/book/game-development/9781785883910/9/ch09lvl1sec96/getting-up-from-a-ragdoll). *Unity 5.x Animation Cookbook*. Packt. Retrieved December 25, 2026.
7. Tao, T.; Wilson, M.; Gou, R.; et al. (2022). ["Learning to Get Up"](https://doi.org/10.1145/3528233.3530697). *SIGGRAPH '22 Conference Proceedings*. doi:10.1145/3528233.3530697.
8. He, X.; Dong, R.; Chen, Z.; et al. (2025). ["Learning Getting-Up Policies for Real-World Humanoid Robots"](https://arxiv.org/html/2502.12152v2).
9. Takahashi, Dean (July 29, 2020). ["Fall Guys: Ultimate Knockout: How Mediatonic crafted a cute battle royale"](https://gamesbeat.com/fall-guys-ultimate-knockout-how-mediatonic-crafted-a-cute-battle-royale/). *GamesBeat*. Retrieved December 25, 2026.
10. Edge Staff (December 30, 2020). ["King of the castle: The story behind the server-smashing success of Fall Guys"](https://www.gamesradar.com/king-of-the-castle-the-story-behind-the-server-smashing-success-of-fall-guys). *GamesRadar+*. Retrieved December 25, 2026.
