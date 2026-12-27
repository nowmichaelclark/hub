# Getting up after a fall

---

**Getting up after a fall** is the movement from lying on the ground back to a stable upright posture. In animals and robots it is often called self-righting. Studies of people, insects and robots describe several ways to do it, such as passing through a sitting or crawling position, pushing against the ground with limbs or wings, or having a body shape that tips back by itself.

In games, a character that falls under physics can return to its feet in more than one way. The game can store the pose in which the body came to rest and blend from it into a prepared movement, or a controller can drive the simulated body back to its feet. Research on physics-based characters has shown that such a controller can be learned, and that the motions it finds depend on the strength of the character. Falling can also be a part of the fun, as in *Fall Guys*, although its makers reduced how often it happens.

**Contents**

- 1 How people rise
- 2 Self-righting in animals and robots
- 3 Returning from a ragdoll to animation
- 4 Characters that learn to get up
- 5 Falls in play
- 6 See also
- 7 References

## How people rise

Neil Alexander and colleagues at the University of Michigan timed people as they rose from the floor. In a study from 1997, young adults needed on average 1.4 to 2.6 seconds without support, depending on the starting position, and healthy older adults with a mean age of 73 took about twice as long. Starting on all fours was fastest for every group and could cut the time by up to half compared with starting on the back.[1]

A second study by the same group, from 2000, looked at the positions that people pass through. Young adults used about two positions on the way, mostly sitting and crouching. Older women in supported housing who could still rise by themselves needed about 17 seconds and more than three positions. Many of them went through all fours or a "bear walk", in which the legs are extended and the feet and at least one hand touch the floor. The authors presumed that keeping arms and legs on the floor makes the body more stable.[2]

## Self-righting in animals and robots

A 2024 review by Chen Li of Johns Hopkins University sorts the methods of animals into a few groups. Animals push with legs, wings, tails or the head and neck, change the shape of the body, rely on a shape and a center of mass that make lying upside down unstable, or jump by releasing stored energy and land upright by chance. Many species use several of these. The review stresses that righting on the ground is strenuous and often takes several attempts.[3]

The discoid cockroach is one example. It opens its wings against the ground, which pitches the body up, but this push is rarely enough to turn it over. The legs flail at the same time and add a sideways motion that can make the body roll.[3] In 2017, Li and colleagues built a small robot with a rounded shell that opens in two halves like wings. Opening them wider and faster made success more likely and shortened the time, and when the opening was small, opening the two sides unequally helped. The robot needed the energy of its motion to right itself, because a slow push would not have lifted it far enough to tip over.[4]

## Returning from a ragdoll to animation

A ragdoll is a body moved only by physics, as described in [[Ragdolls and dismemberment in 3D|Background/Ragdolls and dismemberment in 3D]]. Its final pose is decided by the physics and not by an animator. Unreal Engine has a feature called pose snapshot that can be used in this case. It records how every bone is placed at that moment, and the animation system then blends smoothly from the stored pose into a getting-up animation and on to normal movement.[5]

The way in which the body lies can call for different movements. A recipe in the *Unity 5.x Animation Cookbook* asks for two getting-up clips, one that starts face down and one that starts face up, in addition to a looping idle animation.[6]

## Characters that learn to get up

A character can also rise by its own simulated strength. In 2022, Tianxin Tao, Matthew Wilson, Ruiyu Gou and Michiel van de Panne of the University of British Columbia presented a method that learns this without recorded human motion. Each attempt starts with a limp fall in a random pose. The default strength limits follow documented values for people. When the limits were fixed at 40 to 60 percent of these values from the start, the character usually failed to find a way to stand. At the full values it found one, but the motions looked unnatural. The researchers therefore began with the full values and lowered them step by step. A last stage slows the motion to as little as a fifth of its speed, and the result can be paused at many points without falling.[7]

Different training runs found different styles. Some characters always turned to lie face down first, and others used one way from the back and another from the front. The method also worked for a character with an arm and a leg in a cast and for one with a missing arm.[7]

Learned methods have also been used on humanoid robots. In 2025, Xialin He, Runpei Dong, Zixuan Chen and Saurabh Gupta described a robot trained in two stages. The first stage looks for a motion that gets the body up, with few limits on speed or force, and the second turns it into a smooth and slow motion that a real robot can perform. The robot rose from its back and from its front on surfaces that included grass and snow.[8]

## Falls in play

In *Fall Guys*, falling over is a source of comedy. The creative director, Jeff Tanton, called it the characters' superpower, and the lead designer, Joe Walsh, said that the comedy is lost when the character stops being like a ragdoll.[9] According to Walsh, the characters fell far more often in early versions, but the team found that a competitive game needs a character that the player can trust. The artist Rob Jackson said that the bodies have a vinyl padding so that they do not seem to come to harm, and compared the characters to children who tumble and get up laughing.[10]

## See also

- [[Active ragdolls|Background/Active ragdolls]]
- [[Gaits for a body with missing limbs|Background/Gaits for a body with missing limbs]]
- [[Procedural animation|Background/Procedural animation]]
- [[Failure and respawning in games|Background/Failure and respawning in games]]
- [[Fairness in physics games|Background/Fairness in physics games]]
- [[Learned controllers for simulated characters|Background/Learned controllers for simulated characters]]

## References

1. Alexander, N. B.; Ulbrich, J.; Raheja, A.; et al. (1997). ["Rising from the Floor in Older Adults"](https://deepblue.lib.umich.edu/bitstream/2027.42/111267/1/j.1532-5415.1997.tb03088.x.pdf). *Journal of the American Geriatrics Society*. 45 (5): 564–569.
2. Ulbrich, J.; Raheja, A.; Alexander, N. B. (2000). ["Body Positions Used by Healthy and Frail Older Adults to Rise from the Floor"](https://deepblue.lib.umich.edu/bitstream/2027.42/111270/1/j.1532-5415.2000.tb03874.x.pdf). *Journal of the American Geriatrics Society*. 48 (12): 1626–1632.
3. Li, C. (2024). ["Recent Progress in the Physical Principles of Dynamic Ground Self-Righting"](https://li.me.jhu.edu/wp-content/uploads/2024-ICB.pdf). *Integrative and Comparative Biology*. 64 (3): 674–693. doi:10.1093/icb/icae124.
4. Li, C.; Kessens, C. C.; Fearing, R. S.; et al. (2017). ["Mechanical principles of dynamic terrestrial self-righting using wings"](https://li.me.jhu.edu/wp-content/uploads/2017-AR.pdf). *Advanced Robotics*. doi:10.1080/01691864.2017.1372213.
5. ["Animation Pose Snapshot in Unreal Engine"](https://dev.epicgames.com/documentation/unreal-engine/animation-pose-snapshot-in-unreal-engine). *Epic Developer Community*. Epic Games. Retrieved December 25, 2026.
6. ["Getting up from a ragdoll"](https://subscription.packtpub.com/book/game-development/9781785883910/9/ch09lvl1sec96/getting-up-from-a-ragdoll). *Unity 5.x Animation Cookbook*. Packt. Retrieved December 25, 2026.
7. Tao, T.; Wilson, M.; Gou, R.; et al. (2022). ["Learning to Get Up"](https://doi.org/10.1145/3528233.3530697). *SIGGRAPH '22 Conference Proceedings*. doi:10.1145/3528233.3530697.
8. He, X.; Dong, R.; Chen, Z.; et al. (2025). ["Learning Getting-Up Policies for Real-World Humanoid Robots"](https://roboticsproceedings.org/rss21/p063.html). *Proceedings of Robotics: Science and Systems*. doi:10.15607/RSS.2025.XXI.063.
9. Takahashi, Dean (July 29, 2020). ["Fall Guys: Ultimate Knockout: How Mediatonic crafted a cute battle royale"](https://gamesbeat.com/fall-guys-ultimate-knockout-how-mediatonic-crafted-a-cute-battle-royale/). *GamesBeat*. Retrieved December 25, 2026.
10. ["King of the castle: The story behind the server-smashing success of Fall Guys"](https://www.gamesradar.com/king-of-the-castle-the-story-behind-the-server-smashing-success-of-fall-guys). *GamesRadar+*. December 30, 2020. Retrieved December 25, 2026.
