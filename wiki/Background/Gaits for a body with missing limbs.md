# Gaits for a body with missing limbs

---

**Gaits for a body with missing limbs** are the ways of walking that animals, robots and simulated characters find when they have fewer limbs than their body was built for. A gait is the pattern in time in which the limbs touch and leave the ground, such as a walk or a trot. In biology, studies of three-legged dogs and of insects with amputated legs show that the remaining limbs and the trunk change their movement in coordinated ways. In robotics, machines have been made to find a new gait after damage by testing models of their own body or by searching a stored library of gaits. In games, the same need arises when players build creatures of any shape, as in Spore.

**Contents**

- 1 Animals
  - 1.1 Dogs on three legs
  - 1.2 Insects
- 2 Robots
- 3 Games
- 4 See also
- 5 References

## Animals

### Dogs on three legs

A 2015 study in The Veterinary Journal measured nine healthy dogs running on a treadmill while one hind leg was held up in a sling, to imitate the loss of that leg.[1] The joint angles changed in all three remaining legs, both while each foot was on the ground and while it swung forward.[1] The remaining hind leg changed most, then the forelimb on the opposite side, and the forelimb on the same side changed least. The forelimbs were held further back, which fits less weight on the hind leg, and the upper parts of each leg changed more than the lower parts.[1] The pelvis stayed tipped forward, and the authors concluded that walking on three legs needs coordinated changes in both the limbs and the trunk.[1]

Twelve dogs that had really lost a leg were filmed for a study in the Proceedings of the Royal Society B in 2026. At high speed they used a gait with three beats, like a gallop. At low speed, some let the complete pair of legs walk while the single leg kept its own, nearly constant rate, at times with more than one step to each step of the pair.[2]

### Insects

Many insects walk with a tripod gait, in which three legs move together while the other three hold the body up. Dai Owaki and colleagues studied crickets in a paper in Scientific Reports in January 2021. Intact crickets used a pattern close to a four-legged walk at low speed and close to a tripod at high speed.[3] After the middle legs were cut off at the joint nearest the body, diagonal pairs of legs touched down at almost the same time, a pattern that the authors call a trot.[3] The study also cites earlier work: cockroaches change the paths of their leg tips after losing one or two legs, and the gait of stick insects depends on which legs were removed.[3] The authors suggest that a built-in link in the nervous system favors moving the two middle legs together, and that signals from sense organs in the legs normally override it to give the usual alternating gait.[3]

## Robots

Josh Bongard, Viktor Zykov and Hod Lipson reported a four-legged robot shaped like a starfish in the journal Science in November 2006. The robot was not programmed to walk. It built several competing models of its own body, tested them with movements chosen to tell the models apart, and improved them from the results.[4] After it had learned to move, usually in a motion like an inchworm, the researchers removed part of one leg, and the robot ran 16 cycles of simulation to find a new gait.[4]

In 2015, Nature reported on a six-legged robot that recovers from damage such as a lost foot or a stuck knee.[5] Before use, the robot was given a library of about 13,000 walking patterns, worked out in advance with a computer model of the robot. After damage it does not try to find the fault; it tries patterns from the library until one gives acceptable performance again, usually in a minute or less.[5] In some cases hopping turned out to be the robot's most efficient way to move.[5]

## Games

Players of Spore build creatures with bodies that the game's animators never saw. A paper presented at SIGGRAPH 2008, "Real-Time Motion Retargeting to Highly Varied User-Created Morphologies", described how Spore handled this.[6] Its authors were Chris Hecker, Bernd Raabe, Ryan W. Enslow, John DeWeese, Jordan Maynard and Kees van Prooijen, and it appeared in *ACM Transactions on Graphics*.[7] Animators posed and keyed motion with familiar tools, the motion was stored in a form that did not depend on any one body, and during play the game turned it into pose targets for that creature and solved them with an inverse kinematics solver.[6]

## See also

- [[Procedural animation|Background/Procedural animation]]
- [[Active ragdolls|Background/Active ragdolls]]
- [[Verlet and position-based dynamics|Background/Verlet and position-based dynamics]]
- [[Swimming in land mammals|Background/Swimming in land mammals]]
- [[Getting up after a fall|Background/Getting up after a fall]]
- [[Health and injury in games|Background/Health and injury in games]]
- [[Gaits from oscillators|Background/Gaits from oscillators]]
- [[Learned controllers for simulated characters|Background/Learned controllers for simulated characters]]

## References

1. ["Kinematic adaptations to tripedal locomotion in dogs"](https://doi.org/10.1016/j.tvjl.2015.03.003). *The Veterinary Journal*. 204 (2): 192–200. May 2015. doi:10.1016/j.tvjl.2015.03.003.
2. Self Davies, Z. T.; Savage, A. L.; Usherwood, J. R. (2026). ["Locomotion on three legs: the tripedal gaits of canine amputees"](https://doi.org/10.1098/rspb.2025.3159). *Proceedings of the Royal Society B*. 293 (2069). doi:10.1098/rspb.2025.3159.
3. Owaki, D.; Aonuma, H.; Sugimoto, Y.; et al. (2021). ["Leg amputation modifies coordinated activation of the middle leg muscles in the cricket Gryllus bimaculatus"](https://doi.org/10.1038/s41598-020-79319-6). *Scientific Reports*. doi:10.1038/s41598-020-79319-6.
4. Steele, Bill (November 16, 2006). ["Cornell robot discovers itself and adapts to injury when it loses one of its limbs"](https://news.cornell.edu/node/277052). *Cornell Chronicle*. Retrieved December 13, 2026.
5. Castelvecchi, D. (2015). ["'Instinctive' robot recovers from injury fast"](https://doi.org/10.1038/nature.2015.17641). *Nature*. doi:10.1038/nature.2015.17641.
6. ["Spore Experts Share Animation Techniques at SIGGRAPH 2008"](https://www.cgw.com/Press-Center/Siggraph/2008/Spore-Experts-Share-Animation-Techniques-at-SIGG.aspx). *Computer Graphics World*. August 12, 2008. Retrieved December 13, 2026.
7. Hecker, Chris; Raabe, Bernd; Enslow, Ryan W.; DeWeese, John; Maynard, Jordan; van Prooijen, Kees (August 2008). ["Real-time Motion Retargeting to Highly Varied User-Created Morphologies"](https://doi.org/10.1145/1360612.1360626). *ACM Transactions on Graphics*. 27 (3): article 27. doi:10.1145/1360612.1360626.
