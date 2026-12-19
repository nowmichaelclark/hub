# The Dirichlet distribution

---

In probability theory and statistics, the **Dirichlet distribution** is a family of probability distributions whose values are lists of positive numbers that add up to one. Each draw can therefore act as a set of proportions or weights: the shares of a whole, the chances of several outcomes, or the amounts of several sources in a blend. One positive parameter for each entry sets the shape of the distribution. The ratios between the parameters fix the average share of each entry, and their sum, the concentration, sets how far single draws stray from that average. Very small parameters give lopsided draws in which one entry takes nearly everything, parameters that all equal one spread the draws evenly over every possible list, and very large parameters give draws close to the average.

The distribution is the many-entry form of the beta distribution and carries the name of the mathematician Johann Peter Gustav Lejeune Dirichlet. The usual way to sample it draws one gamma-distributed random number for each entry and divides each number by their total, although very small parameters need another method. NumPy, SciPy, Stan, the Wolfram Language and the Rust library rand_distr all offer it. It supplies random weights in statistics, the topic mixture of each document in the text model called latent Dirichlet allocation, and part of a Princeton system that learns the states of a song and rearranges them into new audio.

| **Dirichlet distribution** | |
|---|---|
| Field | Probability theory and statistics |
| Values | Lists of K positive numbers that sum to one |
| Parameters | K positive concentration parameters, `a_1` to `a_K` |
| Mean of entry i | `a_i / a0`, where `a0` is the sum of the parameters |
| Two-entry case | The beta distribution |
| Even spread | All parameters equal to one |
| Usual sampler | Gamma variates divided by their sum |
| Named for | Johann Peter Gustav Lejeune Dirichlet (1805-1859) |

**Contents**

- 1 Definition
- 2 History and software
- 3 Principles
  - 3.1 Mean and spread
  - 3.2 The concentration parameter
  - 3.3 Relation to the beta distribution
- 4 Sampling
  - 4.1 The gamma method
  - 4.2 Very small parameters
  - 4.3 Other methods
- 5 Applications
  - 5.1 Random proportions and blends
  - 5.2 Topic models
  - 5.3 Music
- 6 See also
- 7 References

## Definition

A Dirichlet distribution with K entries has K parameters, one for each entry. Each draw is a vector `x = (x_1, ..., x_K)` in which every entry `x_i` is greater than zero and all the entries together sum to one. NumPy calls the parameters positive concentration parameters and writes them as a vector alpha.[1] In the terms of David Blei, Andrew Ng and Michael Jordan, a vector with k entries that are not negative and that sum to one lies in the (k - 1)-simplex, the set of all such vectors.[2] The number in the name is one less than the number of entries because the last entry is fixed once the others are known. Luc Devroye's textbook defines the distribution in this way, with k free entries and a last entry equal to one minus their sum.[3]

The probability density gives the relative likelihood of each possible vector. In words, it multiplies together every entry raised to the power of its parameter minus one, and then divides by a constant that makes the total probability equal to one. SciPy writes it as `f(x) = (1 / B(a)) * x_1^(a_1 - 1) * x_2^(a_2 - 1) * ... * x_K^(a_K - 1)`. Here `f(x)` is the density at the vector `x`, `a_i` is the parameter of entry `i`, and `B(a)` is the normalizing constant, equal to `Γ(a_1) * Γ(a_2) * ... * Γ(a_K) / Γ(a_1 + a_2 + ... + a_K)`, in which `Γ` is the gamma function. Every parameter must be positive.[4] The Stan Functions Reference warns that a vector with any entry exactly equal to zero or one has a probability of zero, so its log probability is minus infinity.[5]

## History and software

The documentation of the R package LaplacesDemon names Johann Peter Gustav Lejeune Dirichlet (1805-1859) as the inventor of the distribution.[6] The Wolfram Language, which also calls it the multivariate beta distribution, added it in version 8 in 2010 and updated it in version 10.4 in 2016.[7] SciPy added `scipy.stats.dirichlet` in version 0.15.0.[4] Stan has had the sampling function `dirichlet_rng` since its version 2.0.[5]

The distribution also appears in reference works on simulation and machine learning. Devroye's book *Non-Uniform Random Variate Generation* treats it in Section XI.4, within a chapter on multivariate distributions.[3] Blei, Ng and Jordan built latent Dirichlet allocation on it in the Journal of Machine Learning Research in 2003.[2] A tutorial report from the University of Washington by Bela Frigyik, Amol Kapila and Maya Gupta covers the distribution together with related processes, such as the Dirichlet process, the Pólya urn and the Chinese restaurant process.[8]

## Principles

### Mean and spread

The average value of each entry is its parameter divided by the sum of all the parameters. LaplacesDemon writes this as `E(x_i) = a_i / a0`, where `E` means the expected value and `a0` is the sum `a_1 + a_2 + ... + a_K`. The mean therefore depends only on each parameter's share of the total, so the parameters (2, 2, 4) and (20, 20, 40) give the same mean, (0.25, 0.25, 0.5).[6]

The sum `a0` controls the spread around the mean. Justin Bois's Probability Distribution Explorer, prepared at Caltech, gives the variance as `var(x_i) = m_i (1 - m_i) / (1 + a0)`, where `m_i` is the mean of entry `i`.[9] For a fixed set of means, a larger `a0` gives a smaller variance, so the draws stay closer to the mean. The entries pull against each other, since a large value in one entry leaves less of the fixed total for the rest, and so the covariance of two different entries `i` and `j` is negative: `cov(x_i, x_j) = -m_i m_j / (1 + a0)`.[9]

The SciPy documentation gives a worked case with the parameters 0.4, 5 and 15, whose sum is 20.4. The means are about 0.0196, 0.2451 and 0.7353, and the variances are about 0.0009, 0.0087 and 0.0091.[4]

### The concentration parameter

A Dirichlet distribution in which every parameter has the same value is called symmetric. LaplacesDemon calls that single value the concentration parameter, and it notes that symmetric forms often serve as vague priors that favor no entry. The same page describes the parameters as prior sample sizes: the density expresses a belief about the chances of k competing events after each event has been seen `a_i - 1` times.[6]

The Stan Functions Reference shows the effect with draws of ten entries. When every parameter is one, the distribution is uniform over all possible vectors, but a single entry is not uniform between zero and one. Its draws gather below one tenth, and the chance that one entry is greater than one tenth is only 39 percent. With every parameter at 0.001, the draws move to the corners of the simplex: in each draw one entry is close to one and the others are close to zero. With every parameter at 1,000, every entry of every draw is about 0.10.[5]

### Relation to the beta distribution

NumPy describes the Dirichlet distribution as a multivariate generalization of the beta distribution.[1] With two entries it is exactly a beta distribution, whose two parameters are `a_1` and `a_2`.[9] The beta distribution also describes each entry on its own. Devroye states that a single entry of a Dirichlet vector has a beta distribution, with the parameter of that entry and the sum of the other parameters as its two parameters.[3]

Entries can also be merged. Devroye's exercises show that if the last entries of a Dirichlet vector are lumped into one by adding them, the result is again a Dirichlet vector, whose last parameter is the sum of the parameters that were lumped together.[3]

## Sampling

### The gamma method

The common way to draw a Dirichlet vector starts with K independent random numbers from gamma distributions, one for each entry, where the gamma distribution of entry `i` has shape `a_i`. Each number is then divided by the sum of all of them: `x_i = y_i / (y_1 + y_2 + ... + y_K)`, where `y_i` is the gamma number of entry `i`. NumPy uses this property to compute its samples.[1] Devroye states it as Theorem 4.1 and adds that the resulting vector is independent of the sum. He notes that this suggests a Dirichlet generator built from gamma generators.[3] The scale of the gamma distributions does not matter, provided that all of them share it.[9]

Devroye also gives a route through independent beta random numbers, but he says that it is typically more expensive than the gamma route.[3] The Rust crate rand_distr uses the gamma method, under the name `DirichletFromGamma`, for most parameter values.[10]

### Very small parameters

The gamma method has trouble when all the parameters are tiny. For that case rand_distr switches to `DirichletFromBeta`, a stick-breaking method that draws beta random numbers one after another. It does so only when every parameter is 0.1 or less. A comment in its source says that this limit uses the faster gamma method over as wide a range as possible while keeping the chance of NaN (not a number) results negligibly small. A test comment notes that with parameters of 0.001, the gamma method would give NaN in about 10 percent of samples.[10]

Libraries also reject bad parameters. rand_distr returns an error if the vector has fewer than two entries, or if a parameter is zero, negative, NaN, infinite or subnormal.[10] NumPy raises a ValueError if any parameter is less than zero.[1] SciPy notes that the arrays its sampler returns are transposed relative to the arrays that its density functions expect.[4]

### Other methods

The tutorial by Frigyik, Kapila and Gupta compares three ways to generate samples: stick-breaking, the Pólya urn and drawing gamma random variables.[8] Devroye adds a link to spacings, the gaps between uniform random numbers placed in order. When all the parameters are positive whole numbers, the entries can be seen as spacings of order `a_i` in a sorted uniform sample, and he calls non-integer parameters the only novelty. With every parameter equal to one, his Theorem 4.3 reduces to a known property of spacings.[3]

## Applications

### Random proportions and blends

The NumPy documentation illustrates the distribution with strings of length 1.0 cut into three pieces. Each piece has a set average length, but the sizes vary from string to string. The example draws 20 strings with the parameters 10, 5 and 3, so that by the mean formula the pieces average about 0.56, 0.28 and 0.17 of each string, and it plots them as a stacked bar chart.[1]

A draw can also serve as a set of random weights. Among the applications in the Wolfram Language documentation is bootstrap estimation with Dirichlet distributions of unit parameters as the random weights. The same documentation lists dice accuracy, word frequencies in text, data mining, machine learning and computer vision among its uses.[7] When such weights mix several sources, such as sounds, colors or presets, the concentration sets the character of the blends. Following the Stan examples, parameters of one give every possible mixture the same chance, large equal parameters keep each blend near an even mix, and small parameters give blends in which one source dominates.[5]

### Topic models

Latent Dirichlet allocation, from Blei, Ng and Jordan, treats each document in a collection as a mixture of k topics. For each document the model draws a vector of topic proportions from a Dirichlet distribution. Each word then picks a topic according to those proportions and is drawn from that topic's distribution over words. The authors chose the Dirichlet distribution because it is convenient on the simplex, belongs to the exponential family and is conjugate to the multinomial distribution, which makes inference and parameter estimation tractable. They also gave the word distributions of the topics a symmetric Dirichlet prior for smoothing.[2] NumPy also describes the Dirichlet distribution as a conjugate prior of the multinomial in Bayesian inference.[1]

### Music

In [[algorithmic composition|Background/Algorithmic composition]] research, Matthew Hoffman, Perry Cook and David Blei of Princeton University used a hierarchical Dirichlet process hidden Markov model to recompose recorded music. They cut the dance-pop song "Chewing Gum" by Annie into windows of 1,024 samples and described each window by its RMS power and its first 20 log-frequency cepstral coefficients, a smoothed description of its spectrum that leaves out fine detail. The model grouped the windows into hidden states, inferred the number of states from the data, and learned the transitions between them. In the finite approximation that the authors used for inference, the state weights and the transition probabilities of each state are drawn from Dirichlet distributions.[11]

To make new audio, the system runs a Markov chain over the learned states and draws a feature vector for each state. It then turns the features back into sound, either by feature-based synthesis or by mosaicing, in which windows from the original recording with the same state label are crossfaded together. The authors halved the variance of each state's distribution to make the output less noisy.[11]

## See also

- [[Seeded randomness|Background/Seeded randomness]]
- [[Seeded variety that stays good|Background/Seeded variety that stays good]]
- [[Pink noise and smooth randomness|Background/Pink noise and smooth randomness]]
- [[History of generative music|Background/History of generative music]]

## References

1. ["numpy.random.Generator.dirichlet"](https://numpy.org/doc/stable/reference/random/generated/numpy.random.Generator.dirichlet.html). *NumPy Manual*. Retrieved December 19, 2026.
2. Blei, D. M.; Ng, A. Y.; Jordan, M. I. (2003). ["Latent Dirichlet Allocation"](https://www.jmlr.org/papers/volume3/blei03a/blei03a.pdf). *Journal of Machine Learning Research*. 3: 993-1022.
3. Devroye, Luc. ["Chapter Eleven: Multivariate Distributions"](https://luc.devroye.org/chapter_eleven.pdf). *Non-Uniform Random Variate Generation*. Retrieved December 19, 2026.
4. ["scipy.stats.dirichlet"](https://docs.scipy.org/doc/scipy/reference/generated/scipy.stats.dirichlet.html). *SciPy v1.18.0 Manual*. Retrieved December 19, 2026.
5. ["Simplex Distributions"](https://mc-stan.org/docs/functions-reference/simplex_distributions.html). *Stan Functions Reference*, version 2.40. Retrieved December 19, 2026.
6. ["Dirichlet Distribution"](https://search.r-project.org/CRAN/refmans/LaplacesDemon/html/dist.Dirichlet.html). *LaplacesDemon 16.1.6 reference manual*. CRAN. Retrieved December 19, 2026.
7. ["DirichletDistribution"](https://reference.wolfram.com/language/ref/DirichletDistribution.html). *Wolfram Language Documentation*. Wolfram Research. Retrieved December 19, 2026.
8. Frigyik, Bela A.; Kapila, Amol; Gupta, Maya R. ["Introduction to the Dirichlet Distribution and Related Processes"](https://vannevar.ece.uw.edu/techsite/papers/refer/UWEETR-2010-0006.html). *UWEE Technical Report UWEETR-2010-0006*. University of Washington. Retrieved December 19, 2026.
9. Bois, Justin. ["Dirichlet distribution"](https://distribution-explorer.github.io/multivariate_continuous/dirichlet.html). *Probability Distribution Explorer*. California Institute of Technology. Retrieved December 19, 2026.
10. ["dirichlet.rs"](https://docs.rs/crate/rand_distr/latest/source/src/multi/dirichlet.rs). *rand_distr 0.6.0 source*. Docs.rs. Retrieved December 19, 2026.
11. Hoffman, Matthew D.; Cook, Perry R.; Blei, David M. ["Data-Driven Recomposition using the Hierarchical Dirichlet Process Hidden Markov Model"](https://soundlab.cs.princeton.edu/publications/hdphmm_icmc2008.pdf). *Princeton Sound Lab*. Princeton University. Retrieved December 19, 2026.
