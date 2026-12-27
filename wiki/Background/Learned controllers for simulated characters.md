# Learned controllers for simulated characters

---

A **learned controller** moves a physically simulated character with a neural network that was trained by trial and error. The network reads the state of the body and gives a target angle for each joint; motors in the simulation pull the joints there. Because the body is simulated, it stumbles, catches itself and reacts to a push without an animation for each case.

The method grew out of hand-made controllers that kept a figure on its feet with a few rules. In 2018, a network learned acrobatic moves by copying recordings, and later work replaced the copy with a judge that only asks if the style looks right. By 2026, one network could be trained on hundreds of hours of motion, a large commercial game shipped learned enemies, and robots kept walking after they had lost a leg. Training needs hours to weeks on strong computers. Running a small network is cheap, but the physics it steers must be the same as in training.

| **Learned controllers for simulated characters** | |
|---|---|
| Type | Reinforcement learning with a physics engine |
| Output | Target angles for joint motors, about 30 to 50 times a second |
| Size of a policy | Often two layers of 1,024 and 512 units |
| Training | Tens of millions of steps, from hours to weeks |
| In a shipped game | *ARC Raiders*, walking of legged enemies |

**Contents**

- 1 How it works
  - 1.1 The loop
  - 1.2 Copying a recording
  - 1.3 A judge of style
- 2 One network for many motions
- 3 Lost limbs
- 4 In a shipped game
- 5 Limits
- 6 See also
- 7 References

## How it works

### The loop

The controller of DeepMimic, published in 2018 by Xue Bin Peng and colleagues, is still the basic pattern. The physics ran 1,200 steps a second. Thirty times a second a network with two hidden layers, of 1,024 and 512 units, read the positions and speeds of the body parts and gave a target angle for each joint. A spring-like motor, a [[PD controller|Background/Active ragdolls]], turned the joint toward it.[1]

*What runs in the game, in pseudocode[1]*

```text
every 1/30 s:
  s = positions, rotations and speeds of all parts, seen from the root
  h1 = max(0, W1*s + b1)
  h2 = max(0, W2*h1 + b2)
  target = W3*h2 + b3
every physics step:
  torque[j] = kp[j]*(target[j] - angle[j]) - kd[j]*speed[j]
```

With about 200 inputs and 30 outputs, this network has about 750,000 weights. One pass is that many multiplications, or about 22 million a second for one character, which a single processor core can do. The physics engine usually costs more.

### Copying a recording

The network learns from a score. In DeepMimic, 70% of it came from copying a recording and 30% from a task such as facing a direction. The copying score is a weighted sum of four terms, each between 0 and 1:[1]

```text
r = 0.65*exp( -2 * sum over joints of (angle error)^2)
  + 0.10*exp(-0.1* sum over joints of (speed error)^2)
  + 0.15*exp(-40 * sum over hands and feet of (position error)^2)
  + 0.10*exp(-10 * (center of mass error)^2)
```

Two tricks made hard moves learnable. Each attempt starts at a random moment of the recording, so that the end of a backflip is practiced before the start works. And an attempt ends as soon as the head or the body touches the ground.[1] With both, a backflip reached a score of 0.79, against 0.38 without the early end.[1] One move took about 60 million samples, or two days on an eight-core processor.[1]

### A judge of style

Following one recording step by step fixes the timing. Adversarial motion priors, published in 2021, remove this. A second network learns to tell pairs of neighboring poses of the recordings from those of the simulated character. If `D` is its answer, trained toward 1 for recordings and -1 for the character, the score for style is `max(0, 1 - 0.25 x (D - 1)^2)`, and it is added to the score of the task.[2] The character is then free to use any mixture of the recorded moves that does the job.[2]

## One network for many motions

PARC, shown at SIGGRAPH 2025, starts from 14 minutes of recordings of climbing and vaulting. One model proposes new motion for new ground, a simulated character tries to perform it, and what it achieves is added to the data. After four rounds the character could perform 68% of the test motions, against 27% after the first. The work took about a month on one graphics card.[3]

GPC, shown at SIGGRAPH 2026, works on a far larger scale. A first network was trained to follow about 600 hours of recordings and turns motion into a small vocabulary of codes. A second one, built like a language model, learns to continue a series of codes. In tests it stayed on its feet after a push of 2.4 m/s in 68% of the cases, against 44% for an older kind of model. It was trained on 24 data center graphics cards and shown running on an RTX 4090.[4]

## Lost limbs

ReLimb, a preprint of December 2026, trains one controller for a robot with four legs that end in wheels. In training, parts of the left legs were removed or lost their power, and the network was built so that left and right are mirror images, so the right side needed no training. The network was not told what was missing. It received only the last tenth of a second of its own sensor readings and a list of motors that did not answer. In simulation, 97% of the attempts over 448 kinds of damage kept the robot moving, and in 22 trials with the real robot it never fell. (Preprint, not peer reviewed.)[5]

Other work searches at the moment of the damage. [[Gaits for a body with missing limbs|Background/Gaits for a body with missing limbs]] describes robots that try gaits from a stored library.

## In a shipped game

Embark Studios used learned controllers for the legged machines of *ARC Raiders*. Martin Singh-Blom, who led the work, said in March 2026 that only the movement is learned: a hand-written behavior tree decides where a machine goes and what it does, and the machines do not learn from players.[6] According to a report on his talk at the Game Developers Conference the same month, each task such as walking, stopping or stomping has its own network, an animator draws walk cycles that serve as the recordings for a judge of style, and to get one robot's gait to an acceptable level took years.[7]

## Limits

- **The physics is part of the controller.** A network trained in one engine fits that engine, its step length and the weights of the body. DeepMimic's networks failed almost completely when they were put on another body without new training.[1]
- **Taste is hard to train.** The score must say what looks good. Embark's team of five to ten people nearly dropped the project several times over its quality.[6]
- **Changes are slow.** A new look means a new training run, not a new number.
- **Repeatability.** The network is only sums and products, so it repeats exactly on one machine. Between machines it is as repeatable as the arithmetic of the network library and of the physics engine.

For a character with a simple body and a clear set of gaits, rules written by hand reach the goal sooner. The strength of learned controllers lies in heavy bodies with many legs on broken ground, where no table of cases is long enough.

## See also

- [[Active ragdolls|Background/Active ragdolls]]
- [[Motion matching|Background/Motion matching]]
- [[Gaits from oscillators|Background/Gaits from oscillators]]
- [[Getting up after a fall|Background/Getting up after a fall]]
- [[Ragdoll joints and solver stability|Background/Ragdoll joints and solver stability]]

## References

1. Peng, X. B.; Abbeel, P.; Levine, S.; et al. (2018). ["DeepMimic: Example-Guided Deep Reinforcement Learning of Physics-Based Character Skills"](https://doi.org/10.1145/3197517.3201311). *ACM Transactions on Graphics*. 37 (4). doi:10.1145/3197517.3201311. Authors' copy read.
2. Peng, X. B.; Ma, Z.; Abbeel, P.; et al. (2021). ["AMP: Adversarial Motion Priors for Stylized Physics-Based Character Control"](https://doi.org/10.1145/3450626.3459670). *ACM Transactions on Graphics*. 40. doi:10.1145/3450626.3459670. Authors' copy read.
3. Xu, M.; Shi, Y.; Yin, K.; et al. (2025). ["PARC: Physics-based Augmentation with Reinforcement Learning for Character Controllers"](https://doi.org/10.1145/3721238.3730616). *SIGGRAPH Conference Papers '25*. doi:10.1145/3721238.3730616. Authors' copy read.
4. Shi, Y.; Jiang, Y.; Tessler, C.; et al. (2026). ["GPC: Large-Scale Generative Pretraining for Transferable Motor Control"](https://doi.org/10.1145/3799902.3811038). *SIGGRAPH Conference Papers '26*. doi:10.1145/3799902.3811038. Authors' copy read.
5. Chen, Z.; Pan, F.; Li, X.; et al. (2026). ["ReLimb: Recovering Locomotion After Limb Loss with One Policy on a Wheel-Legged Robot"](https://arxiv.org/abs/2612.08960). Preprint, not peer reviewed.
6. Jagneaux, David (March 31, 2026). ["The Magic of Machine Learning That Powers Enemy AI in Arc Raiders"](https://80.lv/articles/inside-the-magic-of-machine-learning-that-powers-enemy-ai-in-arc-raiders). *80 Level*. Retrieved December 27, 2026.
7. noguchi (March 12, 2026). ["ARC Raiders: how to teach giant many-legged robots to walk (GDC 2026)"](https://www.4gamer.net/games/609/G060942/20260312064/). *4Gamer.net* (in Japanese). Retrieved December 27, 2026.
