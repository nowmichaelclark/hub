# Constrained Markov models in music

---

In computer music, a **constrained Markov model** writes a sequence of notes or chords in a learned style that also obeys rules fixed in advance, such as the last note, the total length, or a ban on copying the source. A plain Markov chain chooses each note from the few before it and cannot plan. The constrained methods first work backward from the end, so that each forward choice already knows how many good endings lie behind it. The result needs no retries and no repairs, and each valid sequence appears with the probability that the chain itself gives it.

François Pachet, Pierre Roy and their colleagues at Sony Computer Science Laboratory in Paris developed the methods from 2011 on. A paper at the NeurIPS conference in December 2026 extended the exact method to chains whose memory has a varying length. The tables are small, the sampling step is a walk along them, and the method uses no neural network.

| **Constrained Markov models in music** | |
|---|---|
| Field | Computer music; constraint programming |
| First exact method | Pachet, Roy and Barbieri (IJCAI, 2011) |
| Rules as automata | Papadopoulos and others (CP, 2015) |
| Limit on copying | MaxOrder automaton (Papadopoulos, Pachet and Roy, 2016) |
| Varying memory | Pachet (NeurIPS, 2026) |
| Preparation | One backward pass over a table |
| Drawing one sequence | One forward walk, no retries |

**Contents**

- 1 The problem
- 2 Rules on single positions
  - 2.1 The backward pass
  - 2.2 A worked example
- 3 Rules written as automata
  - 3.1 Total length and meter
  - 3.2 No copying
- 4 Memory of varying length
  - 4.1 The graph of contexts
  - 4.2 Exact sampling
  - 4.3 When the rules leave nothing
- 5 Cost
- 6 Neural models under rules
- 7 Limits
- 8 See also
- 9 References

## The problem

A Markov chain writes music from left to right, and each choice looks only at the last few notes. A rule about the end, such as a close on the home note, reaches backward over the whole phrase, which conflicts with the short memory of the chain.[1] Three simple repairs are common. A program can throw away every sequence that breaks a rule, which can take a very long time. It can forbid bad notes only when they come up, which can end in a place with no way out. Or it can force the last note, which gives a jump that the style would never make. The second repair also shifts the odds: in the example below, one of two melodies would come out 2.7 times as often as the other, though the chain itself makes it only twice as likely.[1]

Pachet and Roy first treated the task as a search problem with constraints in 2010.[2] That gave control, at a higher cost than plain generation. The methods below keep the control and bring the cost back to that of a chain.

## Rules on single positions

### The backward pass

The first exact method covers rules on single positions (this note must be the home note, that one must not be a leap away) and rules on neighboring pairs. For each position `t` and each note `s`, the program computes `b(t, s)`, the total probability of all valid ways to finish from there. It starts at the end, where the value is 1 for each allowed note, and goes back: `b(t, s) = sum over y of P(y | s) x ok(t+1, y) x b(t+1, y)`.[1]

In the forward walk, the chance of the next note `y` is `P(y | s) x ok(t+1, y) x b(t+1, y) / b(t, s)`. These numbers add up to 1. When the chances of a whole sequence are multiplied, the values of `b` cancel, and what remains is the chain's own probability divided by one constant, the total probability of all valid sequences.[1] So no valid melody is favored or lost. If the constant is 0, no sequence can satisfy the rules, and the program knows this before it draws a note.

### A worked example

The 2011 paper uses three notes, C, D and E. The first note has the odds 1/2, 1/6 and 1/3. From C or E the next note is C, D or E with the odds 1/2, 1/4 and 1/4, and from D it is C or E with 1/2 each. The task is a melody of four notes that ends on D. Of all the melodies that the chain makes, the share that ends on D is 77/384. After the backward pass the first note has the odds 39/77, 12/77 and 26/77, and the note before the last can never be D, because the chain does not repeat it.[1]

## Rules written as automata

Many useful rules are not about one position. A finite automaton is a small machine that reads a sequence symbol by symbol, moves between a fixed number of states, and says at the end whether the sequence is allowed. Alexandre Papadopoulos and colleagues showed in 2015 that such a machine can be joined to the chain. The program runs the same backward pass over pairs of a note and a machine state, and the samples stay exact.[3]

### Total length and meter

To make note lengths add up to exactly `D` units, the machine counts: its states are 0 to `D`, a note of length `d` moves it from `q` to `q + d`, and only `D` is a valid end.[3] States that may not be skipped can stand for bar lines, so that no note crosses them. In a test with words that had to add up to 36 syllables, the method made about 1,100 sequences a second, five times as many as a general constraint solver.[3]

### No copying

A chain with a long memory copies its source. In tests on a novel in verse, a chain that looked back two words copied runs of up to 22 words. The same group built a machine that forbids each run of `M` symbols that occurs in the source. It is made like the Aho-Corasick machine for finding many words in a text at once: its states are the beginnings of forbidden runs, and when a run breaks off, the machine falls back to the longest ending of what it has read that is again the beginning of a forbidden run. Its size grows in proportion to the source.[4]

The rule is severe. With a memory of three words and sequences of 20 words, no sequence at all avoided every run of five words from the source, and even for longer runs less than 1% of the chain's sequences were left.[4]

*The machine that forbids copied runs, in pseudocode*

```text
grams  = every run of M symbols in the source
states = every beginning (0 .. M-1 symbols) of a run in grams

step(q, y):
  w = q followed by y
  repeat:
    if w is in grams:  return FORBIDDEN
    if w is in states: return w
    drop the first symbol of w
```

## Memory of varying length

### The graph of contexts

Chains in real systems look back as far as the data allows: they use the longest ending of the music so far that also occurs in the source, and shorter ones only when needed. The 2011 and 2015 methods treat the last note as the state, so they give wrong odds for such a chain. Pachet's 2026 paper makes the longest known context itself the state. The states are all runs of up to `K` symbols in the source, together with all their endings. After symbol `y` in state `s`, the new state is the longest ending of `s` followed by `y` that is a known context.[5] A source of `m` notes has at most `m x K` such states, far fewer than all possible runs of `K` notes. For a prelude by Bach with 25 different pitches and `K = 6`, there were 3,587 states instead of 244 million.[5]

### Exact sampling

The backward pass then runs over pairs of a context and a machine state, and only over pairs that can be reached.[5]

*Exact sampling under rules, in pseudocode[5]*

```text
prepare(n):                         n = number of notes
  layer[0] = { (start context, start state of the machine) }
  for t in 0 .. n-1:
    for each pair (s, q) in layer[t]:
      for each y with N(s, y) > 0, in a fixed order:
        skip y if position t forbids it
        q2 = step(q, y); skip y if q2 is FORBIDDEN
        s2 = longest known ending of (s followed by y)
        add edge (s, q) -> (s2, q2) with p = N(s, y) / N(s)
        add (s2, q2) to layer[t+1]
  b[n][v] = 1 if v is a valid end, else 0
  for t in n-1 .. 0:
    b[t][v] = sum over edges v -> w of p * b[t+1][w]

draw(rng):
  v = the pair in layer[0]
  for t in 0 .. n-1:
    u = rng() * b[t][v]
    take the first edge at which the running sum of
      p * b[t+1][w] passes u
    write its symbol, go on from its pair w
```

The same tables serve any number of draws. The paper checked the method against a full list of all valid sequences in small cases, and the probabilities agreed to within rounding.[5]

A second idea in the paper saves memory. Music is often learned in all twelve keys. Instead of twelve copies of the source, the program keeps one and looks up the transposed counts when it needs them, with the same results.[5]

### When the rules leave nothing

A long memory and a ban on copying pull against each other. For the Bach prelude, with a ban on runs of five notes from the source, a strict chain with a memory of two had a valid share of 3 in a billion, and with a memory of three or more it had none.[5] The practical answer in the paper is to prepare one table for each memory length. At each note the program uses the longest memory that still has a valid way to the end. In that run nearly all notes used a memory of two, and a few used three.[5] This version no longer draws from one fixed chain, and the paper calls it exact only within each step.

## Cost

For notes alone, the backward pass costs about `n x a x a` steps for `n` notes and `a` symbols, and each draw costs `n x a`.[1] With a machine, `a` becomes the number of pairs that can be reached.[3][5] In the 2026 paper's test, a Python program on a laptop needed about 0.09 seconds to prepare 32 notes with a ban on copying, over about 83,000 edges, and then 0.4 milliseconds for each sequence.[5] Without the ban, the same preparation took 15 milliseconds or less.[5]

The method uses only additions, multiplications and comparisons. With a fixed order of edges and a seeded generator, the same seed gives the same sequence wherever the arithmetic is the same, and the values of `b` can also be kept as whole numbers or fractions. The tables can be prepared before the program is shipped when the rules are known in advance.

## Neural models under rules

The same idea appears in the use of large neural models, but in a weaker form. A program can mask the notes that a grammar forbids at each step, as the SymPAC system does with a finite machine that checks the format of its music and the user's wishes.[6] Masking keeps the output valid, but it does not weigh each choice by what can still follow, so it changes the odds in the way described above. The 2026 paper points out that edits made step by step do not give the true constrained probabilities.[5]

## Limits

The exact results hold for chains with a fixed table and for rules that a finite machine can check.[5] A rule such as "all notes different" needs a machine too large to use, and the 2011 paper gives no guarantee for it.[1] The method controls form and avoids copying, but it does not make the source richer: the 2026 paper tests one prelude and gives no judgment by listeners.[5] Longer plans, such as a second phrase that varies the first, need rules that link distant places, or a separate plan on top.

## See also

- [[Algorithmic composition|Background/Algorithmic composition]]
- [[Expectation and surprise in music|Background/Expectation and surprise in music]]
- [[Structure in generated music|Background/Structure in generated music]]
- [[Seeded randomness|Background/Seeded randomness]]
- [[Generated names and text|Background/Generated names and text]]

## References

1. Pachet, F.; Roy, P.; Barbieri, G. (2011). ["Finite-Length Markov Processes with Constraints"](https://axon.cs.byu.edu/~dan/673/papers/pachet.pdf). *Proceedings of the 22nd International Joint Conference on Artificial Intelligence*. 635–641. doi:10.5591/978-1-57735-516-8/IJCAI11-113.
2. Pachet, F.; Roy, P. (2011). ["Markov constraints: steerable generation of Markov sequences"](https://doi.org/10.1007/s10601-010-9101-4). *Constraints*. 16: 148–172. doi:10.1007/s10601-010-9101-4.
3. Papadopoulos, A.; Pachet, F.; Roy, P.; et al. (2015). ["Exact Sampling for Regular and Markov Constraints with Belief Propagation"](https://www.francoispachet.fr/wp-content/uploads/2021/01/papadopoulos-15b.pdf). *Principles and Practice of Constraint Programming*. Springer. 341–350. doi:10.1007/978-3-319-23219-5_24.
4. Papadopoulos, A.; Pachet, F.; Roy, P. (2016). ["Generating Non-plagiaristic Markov Sequences with Max Order Sampling"](https://www.francoispachet.fr/wp-content/uploads/2021/01/max_order.pdf). *Creativity and Universality in Language*. Springer. doi:10.1007/978-3-319-24403-7_6.
5. Pachet, François (2026). ["Exact Regular-Constrained Variable-Order Markov Generation via Sparse Context-State Belief Propagation"](https://arxiv.org/pdf/2605.07839). Author's copy of a [NeurIPS 2026 paper](https://neurips.cc/virtual/2026/poster/155888).
6. Chen, H.; Smith, J. B. L.; Spijkervet, J.; et al. (2024). ["SymPAC: Scalable Symbolic Music Generation With Prompts And Constraints"](https://www.arxiv.org/pdf/2409.03055v2). *Proceedings of the 25th International Society for Music Information Retrieval Conference*. Authors' copy.
