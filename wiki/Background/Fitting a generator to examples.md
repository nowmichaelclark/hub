# Fitting a generator to examples

---

**Fitting a generator to examples**, also called inverse procedural modeling, means searching for the settings with which a generator makes something like a given thing: a mountain range, a chair, a cave or a drum pattern. The generator runs forward and the search runs backward. Instead of turning twenty knobs by hand, one says what the result should measure and lets a program turn them.

The plain method needs only a generator that runs fast without a display and a list of numbers that describe its results. A few hundred to a few thousand runs often suffice. Newer methods train a neural network on the generator's own output, so that it guesses the settings from a picture within seconds, or they return the whole range of settings that fit.

**Contents**

- 1 The parts
  - 1.1 The numbers to match
  - 1.2 The tolerance
- 2 Searching without slopes
- 3 All settings that fit
- 4 A fast stand-in
- 5 Networks that guess the settings
- 6 Finding the rules
- 7 Using slopes
- 8 Mistakes to avoid
- 9 See also
- 10 References

## The parts

### The numbers to match

A generated world never equals the example point by point, so pictures cannot be compared directly. Both are described by numbers that do not depend on chance: the shares of [[landforms|Background/Measuring terrain realism]], the spread of slopes, the lengths of passages, the density of notes. The settings are good if the numbers agree.

What the numbers leave out, the search will get wrong. Noise fitted to the landforms of real mountains has their ridges and slopes but no rivers, because nobody asked for rivers. Every quality that matters needs a number in the list.

### The tolerance

The numbers of the example have an uncertainty of their own. If the example is a map, it can be cut into quarters, and the spread of the quarters shows how closely a match is worth seeking. Dividing each difference by its spread also puts all numbers on one scale:

`loss = sum over i of |measured_i - wanted_i| / spread_i`

A loss below the typical loss of a quarter is a full success, and further search only fits chance.

## Searching without slopes

A generator with loops, thresholds and random draws has no useful derivative. Search methods that need only the loss work anyway. The simplest good one keeps a mean and a width for each setting:

```text
mean, width = middle and a third of each allowed range
repeat about 8 times:
    draw 50 lists of settings around the mean
    make one world for each, with a new seed, and compute its loss
    keep the best 10
    mean = their mean;  width = their spread, plus a little
```

The new seed for each world is important. With one fixed seed, the search finds settings that suit this seed and not the generator. The CMA-ES method of Nikolaus Hansen works in the same way and also learns which settings go together, for example that more height needs softer noise.[1] It draws `4 + 3 ln(n)` lists in each round for `n` settings, rounded down, and larger groups help if there are many poor corners in which the search could stop.[1] Both run on all processor cores at once, since the worlds of a round do not depend on each other.

## All settings that fit

Often many settings fit equally well, and one answer hides this. Rejection sampling draws settings from the allowed range, makes a world and keeps the settings if the numbers fall within a tolerance.[2] The kept lists are an approximate sample of all settings that explain the example, better the smaller the tolerance. If they fill the whole range of one knob, the numbers say nothing about it. If two knobs form a line, only their combination counts.

A generator can use this cloud directly: each seed draws its settings from it, and all worlds then belong to the same family without being alike. The simple form wastes most of its runs. Neural posterior estimation instead trains a network on pairs of settings and results, and the network then gives the cloud for any new example without new runs.[2] The guide by Michael Deistler and others stresses that the example must lie within what the generator can make, because the network can otherwise give a cloud that is simply wrong.[2]

## A fast stand-in

If one run takes a second or more, a small model can learn to predict its numbers. Carlos Vanegas and others did this for cities in 2012.[3] A neural network trained on 200 to 500 runs predicted measures such as sunlight and the distance to parks in 0.01 milliseconds, while the city generator took 250.[3] Many chains of random steps then searched for settings that meet the wishes of the planner, and the best were checked with the real generator.[3] The estimates were typically within 5 percent.[3]

## Networks that guess the settings

A generator can produce endless training data for its own inverse: draw settings, make the thing, take a picture. The method DI-PCG from 2025 trains a small diffusion model for each generator, with 7.6 million numbers and 20,000 pairs, which took about 30 hours on one graphics card.[4] From a photograph of a chair it finds settings in about 5 seconds, where a chain of random steps with 10,000 tries took nearly three hours.[4] It found the settings of six Infinigen generators, among them chairs, tables, vases and flowers. Something that the generator cannot make is answered with the nearest thing that it can.[4]

Since the result is a list of settings and not a mesh, it stays editable, and it can be varied, animated and stored in a few bytes.

## Finding the rules

Harder is the case in which the rules are unknown too. Jianwei Guo and others find an [[L-system|Background/Procedural plants]] for a drawing of a branching form: a detector finds the pieces, a tree joins them, and a search shortens the grammar by naming what repeats.[5] A weight sets how far rules may be merged. With more merging, the grammar stops being a copy and makes new plants of the same kind.[5] Work with language models that write such rules is on [[Programs that write generators|Background/Programs that write generators]].

## Using slopes

If the generator is a chain of smooth steps, the derivative of the loss for every setting costs only a few times as much as one run, through automatic differentiation. This is worth the effort with hundreds of settings, such as a height for every point of a coarse map. Sorting, thresholds and random choices have to be replaced by soft versions, and a long simulation needs much memory. For the ten or twenty knobs of an ordinary generator, search without slopes is easier and less likely to stop in a poor corner.

## Mistakes to avoid

- **One seed:** compare averages over seeds, or give each run a new one.
- **Too few numbers:** look at the best worlds after each round. If they look wrong and score well, a number is missing.
- **Different grids:** measure the example and the worlds with the same cell size.
- **Narrow ranges:** if the best value of a knob lies at the end of its range, widen the range.
- **Trust in the fit:** check the final settings on fresh seeds that the search never saw.

## See also

- [[Measuring terrain realism|Background/Measuring terrain realism]]
- [[Fitting a synthesizer to a sound|Background/Fitting a synthesizer to a sound]]
- [[Sampling in procedural generation|Background/Sampling in procedural generation]]
- [[Quality diversity search|Background/Quality diversity search]]
- [[Learning taste from choices|Background/Learning taste from choices]]
- [[Programs that write generators|Background/Programs that write generators]]

## References

1. Hansen, Nikolaus (2016). ["The CMA Evolution Strategy: A Tutorial"](https://ar5iv.labs.arxiv.org/html/1604.00772). Tutorial by the method's author, arXiv:1604.00772.
2. Deistler, Michael; Boelts, Jan; Steinbach, Peter, et al. (2025). ["Simulation-Based Inference: A Practical Guide"](https://arxiv.org/abs/2508.12939). Preprint. arXiv:2508.12939.
3. Vanegas, Carlos A.; Garcia-Dorado, Ignacio; Aliaga, Daniel G., et al. (2012). ["Inverse Design of Urban Procedural Models"](https://www.cs.purdue.edu/homes/bbenes/papers/Vanegas12ToG.pdf). *ACM Transactions on Graphics*. 31 (6): 168. doi:10.1145/2366145.2366187.
4. Zhao, Wang, et al. (2025). ["DI-PCG: Diffusion-based Efficient Inverse Procedural Content Generation for High-quality 3D Asset Creation"](https://openaccess.thecvf.com/content/CVPR2025/html/Zhao_DI-PCG_Diffusion-based_Efficient_Inverse_Procedural_Content_Generation_for_High-quality_3D_CVPR_2025_paper.html). *CVPR 2025*. pp. 11061–11072.
5. Guo, Jianwei; Jiang, Haiyong; Benes, Bedrich, et al. (2020). ["Inverse Procedural Modeling of Branching Structures by Inferring L-Systems"](https://doi.org/10.1145/3394105). *ACM Transactions on Graphics*. 39 (5): 155. doi:10.1145/3394105.

*Categories: Procedural generation | Algorithms | Machine learning*
