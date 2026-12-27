# Animating a drawn figure by program

---

**Animating a drawn figure by program** means turning one flat picture of a character into something that moves, with little or no work by hand. The picture has to be cut out, given joints, bent or split into parts, and then driven by a motion. Each step has been automated since about 2005, and systems that do all of them exist since the early 2020s.

There are two ways. One keeps the pixels of the picture and only moves them: the figure is a mesh or a set of paper parts, and the motion comes from recordings of people or from formulas. The other lets a generative model draw what the picture does not show, such as an arm behind the body or a whole new frame. The first repeats exactly and runs on any computer. The second needs a strong graphics card and invents pixels.

| **Animating a drawn figure by program** | |
|---|---|
| Steps | Find the figure, cut it out, find joints, bend, drive |
| Largest test | Animated Drawings, 6.7 million uploaded pictures in nine months |
| Weakest step | Cutting out the figure |
| Useful finding | Arms and legs may be seen from different sides |
| Newer way | Models that split a picture into layers and fill the gaps |

**Contents**

- 1 Moving the pixels that are there
  - 1.1 Finding the figure
  - 1.2 From a recorded walk to a flat one
  - 1.3 The study
- 2 Drawing what is hidden
- 3 What the surveys say
- 4 What a program can take from this
- 5 See also
- 6 References

## Moving the pixels that are there

Harrison Jesse Smith and colleagues described the most used system, Animated Drawings, in ACM Transactions on Graphics in 2023. It was made for children's drawings of people and was open to the public from December 2021. In nine months, more than three million people uploaded 6.7 million pictures.[1]

### Finding the figure

A network finds the box around the figure, and another marks its joints. The figure is cut out with old-fashioned image steps: a threshold that adapts to its surroundings, a closing of small gaps, a fill from the edges, and the choice of the largest shape.[1] This step was the weakest. Only 42% of the masks could be used without a fix by hand, against 90% to 95% of the joints. The main faults were gaps in the outline, limbs that touch the body, and hollow figures.[1]

The cut shape becomes a mesh of triangles. Each triangle belongs to the nearest of nine body parts, and the parts have an order from front to back, so that an arm can pass before the body. When the joints move, the mesh is bent so that each triangle keeps its shape as well as it can.[1]

### From a recorded walk to a flat one

A recorded motion has three dimensions and the drawing has two. The system turns the recorded person to face sideways, projects each limb onto a flat plane, and takes over only the angles, so that limbs keep their drawn length.[1]

The choice of the plane is the interesting part. A walk is clear from the side, and a wave is clear from the front. The program takes all positions of the arms during the clip and finds the direction in which they vary least, with a principal component analysis. If they vary least from front to back, as in a wave, the arms are shown from the front. If they vary least from side to side, as in a walk, they are shown from the side. It does the same for the legs, on their own.[1] So the legs may walk in side view while the arms wave in front view, as in many children's drawings.

```text
for limbs in (arms, legs):
  M = all joint positions of these limbs over the clip, minus their mean
  n = the direction of least spread of M      (last principal axis)
  use the front view if |n . front| > |n . side|, else the side view
  angle of each bone = its direction in that view
move the figure along the page by the recorded step * (its leg / recorded leg)
```

### The study

Sixty-six people compared both versions side by side for four figures and five motions. In 16 of the 20 pairs, a clear majority preferred the version with mixed views.[1] Most of the other cases were a wave of the hand, where the legs hardly move.[1]

## Drawing what is hidden

A picture with an arm in front of the body has no pixels for the part behind the arm. For paper puppets the usual answers are a patch or a pose with the limbs apart. Three projects of 2026 let a model fill the gap.

- **See-through**, by Jian Lin and colleagues, splits one anime picture into up to 19 kinds of layers, fills their hidden parts and guesses their order. It was trained on about 9,000 puppets made by artists, and one picture takes about 74 seconds on an RTX 4090. Artists asked for finer parts, such as separate left and right arms, and some saw typical patterns of generated pictures. (Preprint, not peer reviewed.)[2]
- **Bunraku**, by Jiawei Chen and colleagues, adds the motion. A second network looks at all points of all layers together and predicts how they shift when the head turns. Making this network a hundred times larger did not improve it. (Preprint, not peer reviewed.)[3]
- **Generative Cutout Animation**, by Ivan Puhachov and colleagues, published in Computer Graphics Forum, starts from a skeleton that moves and a text, and makes the paper parts of a new figure that fit all its poses.[4]

## What the surveys say

A survey of 105 papers from 2001 to 2025 by Gaurav Rai and Ojaswa Sharma sorts the field into in-between frames, rigs, motion copied from recordings, and generative models. In their judgment, methods with key poses give the most control and the steadiest motion, rigs are hard to fit to unusual figures, and generative models are the most flexible but slow and less steady from frame to frame. Turning to the viewer, limbs that cover each other, and scenes with several figures are open problems. (Preprint, not peer reviewed.)[5]

## What a program can take from this

- **The view for each limb.** The test with the direction of least spread is short, exact and needs no network. It works for any recorded or simulated motion that should drive a flat puppet.
- **Angles, not places.** Copying the angles keeps the figure's own lengths, and feet will slide a little unless the step is scaled by the length of the leg.
- **Figures with limbs apart.** Most failures came from the picture. A photo or print in which arms and legs do not touch the body saves more work than a better method.
- **Animals.** The public system handles only figures on two legs, and its users asked for four.[1]

## See also

- [[Cutout animation|Background/Cutout animation]]
- [[Background removal|Background/Background removal]]
- [[Automatic anticipation and follow-through|Background/Automatic anticipation and follow-through]]
- [[Motion matching|Background/Motion matching]]
- [[Animating on twos|Background/Animating on twos]]

## References

1. Smith, H. J.; Zheng, Q.; Li, Y.; et al. (2023). ["A Method for Animating Children's Drawings of the Human Figure"](https://doi.org/10.1145/3592788). *ACM Transactions on Graphics*. doi:10.1145/3592788. Authors' copy read.
2. Lin, J.; Li, C.; Qin, H.; et al. (2026). ["See-through: Single-image Layer Decomposition for Anime Characters"](https://arxiv.org/abs/2602.03749). Preprint, not peer reviewed.
3. Chen, J.; Mao, J.; Li, D.; et al. (2026). ["Bunraku: Turning a Single Illustration into an Editable Live2D Character"](https://arxiv.org/abs/2607.27348). Preprint, not peer reviewed.
4. Puhachov, I.; Aigerman, N.; Groueix, T.; et al. (2026). ["Generative Cutout Animation"](https://doi.org/10.1111/cgf.70422). *Computer Graphics Forum*. doi:10.1111/cgf.70422. Abstract read.
5. Rai, G.; Sharma, O. ["Sketch Animation: State-of-the-art Report"](https://arxiv.org/abs/2510.10218). Preprint, not peer reviewed.
