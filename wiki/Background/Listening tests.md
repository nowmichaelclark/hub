# Listening tests

---

In audio engineering and psychoacoustics, a **listening test** is an experiment in which people listen to sounds and report what they hear, so that the perceived difference or quality of audio systems can be measured. Discrimination tests such as ABX ask only whether a difference can be heard at all. Grading tests ask how large an impairment is, on a fixed scale. The International Telecommunication Union (ITU) publishes two standard grading methods: Recommendation ITU-R BS.1116 for small impairments, and MUSHRA (Recommendation ITU-R BS.1534) for intermediate quality. Preference and ranking tests ask listeners to choose between sounds, for example the one that sounds more like a target.

Whether a small difference is really heard is a question of statistics. A listener who only guesses in an ABX test is right half of the time, so a result means something only when the number of correct answers is unlikely under guessing. Few trials make it easy to miss a real but small difference, and a result that is not significant does not show that the sounds are the same. Generative music adds its own problems, because no reference exists for the output, and researchers combine listening tests with objective measures such as distances between sets of musical features.

**Contents**

- 1 Principles
- 2 Discrimination tests
  - 2.1 The ABX task
  - 2.2 Chance and the number of trials
  - 2.3 Missing a real difference
- 3 Grading small impairments
- 4 MUSHRA
- 5 Preference and ranking tests
- 6 Evaluating generative music
- 7 See also
- 8 References

## Principles

A listening test depends on a careful experimental design. ITU-R BS.1116 recommends that experts in experimental design and statistics take part from the start of the planning, and that the test report give enough detail for another person to repeat the study.[1] Both ITU methods are double-blind, and both hide a copy of the reference among the sounds that the listener grades.[2]

Memory for sound over the long and medium term is not reliable, so ITU-R BS.1116 asks that the procedure rely on short-term memory only. It recommends near-instantaneous switching between the sounds, with about 40 ms for the fade down, the change and the fade up, because an instant switch can itself cause artifacts when the two waveforms differ. The switching should make no sound of its own, and the listener should be able to switch without looking, so that the eyes can stay closed.[1]

Fatigue and training also affect the results. ITU-R BS.1116 limits a grading session to 20 to 30 minutes and about 10 to 15 trials. Before the formal test, listeners become familiar with the equipment, the scale and the artifacts under study, and this training can make some weak listeners as good as experts for that test.[1]

## Discrimination tests

### The ABX task

In an ABX trial, the listener hears three sounds. A and B are always different, and X is the same as either A or B. The listener says which one X matches. The order of the sounds is balanced across trials, so that each pair of A and B is presented as ABA, ABB, BAA and BAB.[3]

In 1950, W. A. Munson and Mark B. Gardner of Bell Telephone Laboratories described the "ABX" test in an abstract in the Journal of the Acoustical Society of America. They presented it as a variant of paired comparison: the observer hears A, then B, then X, and judges whether X is more like A or like B. Their equipment coded the whole test on teletype tape, so that large amounts of data were easier to collect.[4]

David Clark of the ABX Company in Troy, Michigan, described a self-contained controller for double-blind audibility tests at the 69th AES Convention in May 1981.[5] A paper with the same abstract, "High-Resolution Subjective Testing Using a Double-Blind Comparator", appeared in the Journal of the Audio Engineering Society in May 1982. It suggests standards for matching the responses of the systems under test, and statistical methods to evaluate the data.[6] In a letter to Stereophile, Clark wrote that a listener may switch between the sounds many times before each answer, so that one listener can make over 1,000 comparisons for the 16 trials that are reported.[7]

### Chance and the number of trials

A listener who hears no difference can still pick the right answer by guessing, with a probability of one half on each trial. The number of correct answers from a guesser follows the binomial distribution. In an example with 16 trials and a chance of 0.5 on each, the probability of 13 or more correct answers by guessing alone is 0.0106.[8] This value is a one-tailed probability, because it counts only results in one direction. A two-tailed probability counts both directions and is twice as large in this example, 0.0212. The choice between the two tests must be made before the data are seen.[8]

Researchers conventionally reject the hypothesis of pure guessing when the probability is below 0.05. This cutoff is called the significance level, or α.[9] ITU-R BS.1116 also says that no significance level is correct in itself, that 0.05 is the traditional choice, and that either a one-tailed or a two-tailed test may be used, depending on the hypothesis.[1]

The number of correct answers needed for a significant result depends on the number of trials. The table below is a calculation made for this page, not a table taken from a source. It uses the binomial distribution, as in the worked example of the Online Statistics Education course.[8] For each number of trials, it gives the smallest number of correct answers for which guessing has a one-tailed probability below 0.05. It also gives the probability that a listener passes when that listener really hears the difference and is right 60% or 70% of the time.

*Calculated for this page (not from a source) with the binomial distribution, by the method in [8]; significance level 0.05, one-tailed; probabilities rounded*

| Trials | Correct answers needed | Chance of passing by guessing | Pass rate if right 60% of the time | Pass rate if right 70% of the time |
| --- | --- | --- | --- | --- |
| 10 | 9 | 0.011 | 0.05 | 0.15 |
| 16 | 12 | 0.038 | 0.17 | 0.45 |
| 20 | 15 | 0.021 | 0.13 | 0.42 |
| 25 | 18 | 0.022 | 0.15 | 0.51 |
| 50 | 32 | 0.033 | 0.34 | 0.86 |
| 100 | 59 | 0.044 | 0.62 | 0.99 |

In this calculation, the chance of passing by guessing is always below 0.05 but not equal to it, because a count of correct answers can only be a whole number. A listener who is right 60% of the time on a real but small difference passes a 16-trial test only about one time in six. Les Leventhal of the University of Manitoba raised this problem in the Journal of the Audio Engineering Society in 1986. He argued that tests with few trials or few listeners, judged at the 0.05 level, carry a high risk of missing differences that are audible, and his paper gives a table of the risks of both kinds of error.[10]

### Missing a real difference

Two kinds of error are possible in a test of this kind. A Type I error rejects a hypothesis that is true, for example a conclusion that a guesser hears a difference. A Type II error fails to reject a hypothesis that is false, for example a conclusion that no difference is heard when the listener does hear it. The significance level is the probability of a Type I error, and the power of a test is one minus the probability of a Type II error.[11]

A result that is not significant does not show that the sounds are the same. It means only that the data do not show a difference, and the test is inconclusive.[11] It is a misconception that such an outcome makes the hypothesis of no difference probably true.[12] ITU-R BS.1116 notes that tests of systems that are close to transparent need more listeners, so that enough of them pass the screening.[1]

In 2016, Joshua Reiss of the Centre for Digital Music at Queen Mary University of London published a meta-analysis in the Journal of the Audio Engineering Society of 18 studies of high-resolution audio, with 450 participants and more than 12,000 trials. According to the university, the analysis found that listeners could tell the formats apart, especially after training, and that trained listeners did so about 60% of the time.[13]

## Grading small impairments

Recommendation ITU-R BS.1116-3, dated February 2015, is the ITU method for audio systems with small impairments. It uses the "double-blind triple-stimulus with hidden reference" method, which the ITU describes as especially sensitive and stable for this purpose. In each trial, one listener at a time can switch freely between three stimuli. A is always the known reference, and the hidden reference and the system under test are assigned at random to B and C.[1]

The listener grades B and C against A on a continuous scale from 1.0 to 5.0, with one decimal place. The labels are "imperceptible" (5.0), "perceptible, but not annoying" (4.0), "slightly annoying" (3.0), "annoying" (2.0) and "very annoying" (1.0). One of B and C should sound the same as A, and any perceived difference from A counts as an impairment. The statistics use the difference between the grade for the system and the grade for the hidden reference.[1]

The hidden reference also tests the listener. For each listener, the difference grades are averaged over all trials. A guesser grades the hidden reference worse about as often as the system, so the average stays near zero. A one-sided t-test, a test of whether an average differs from zero, finds the listeners who did better than guessing, and the data of the others can be left out. The recommendation says that data from 20 listeners is often enough when the conditions are tightly controlled, and that the results hold strictly only for the group of expert listeners who took part.[1]

## MUSHRA

MUSHRA, the "MUlti Stimulus test with Hidden Reference and Anchor", is described in Recommendation ITU-R BS.1534-3, dated October 2015, with editorial amendments in March 2023. It is for systems of intermediate quality, such as audio sent over the Internet at a limited data rate. The ITU says that the BS.1116 method is poor at telling small quality differences apart at the bottom of its scale.[2]

In a MUSHRA trial, the listener has a labeled reference and several stimuli on one screen, and can compare all of them directly. The stimuli include the systems under test, a hidden copy of the reference and a hidden low anchor and a hidden mid anchor. The anchors are the reference sent through low-pass filters, with a cutoff of 3.5 kHz for the low anchor and 7 kHz for the mid anchor. A trial should hold no more than 12 signals. The listener rates each stimulus, for example with a slider, on a continuous scale from 0 to 100, divided into five equal parts labeled "bad", "poor", "fair", "good" and "excellent".[2]

The recommendation excludes a listener who grades the hidden reference below 90 in more than 15% of the test items, or the mid anchor above 90 in more than 15% of the items. The mid-anchor rule does not apply to an item that more than 25% of all listeners rate above 90. If most systems score between 80 and 100, the test may be invalid, and the ITU names naive listeners, material that is not critical, or a wrong choice of test as likely causes. The results are given as means with 95% confidence intervals. As with BS.1116, data from no more than 20 listeners is often enough under tight control. The ITU says that MUSHRA can take much less time than the BS.1116 method, and that the name is often misused for tests that have no reference and anchors.[2]

## Preference and ranking tests

In a pairwise preference test, listeners choose one of two sounds instead of grading each sound on a scale. The evaluation of the Fréchet Audio Distance, a measure for music audio described below, used a test of this kind. Raters heard the same 5 s of music with two different distortions, in random pairs and in random order, and the clean original was included as one of the "distortions". They chose the clip that sounded most like a studio recording, or declared a tie after they had heard both clips twice.[14]

Twenty raters made 69,300 pairwise comparisons in that study, and after some training a rater could judge one pair in under 40 s. The researchers ranked the conditions from the pairs with a Plackett-Luce model, a statistical model that estimates a "worth" value for each item from the outcomes of comparisons.[14]

## Evaluating generative music

Generative music has no correct output to compare against, and this makes the methods above hard to apply. In a paper accepted in 2018, Li-Chia Yang and Alexander Lerch of the Georgia Institute of Technology wrote that judgment by human listeners should always be the final test of creative output. They also wrote that researchers without training in experimental design, or without the resources for a large experiment, have problems with the reliability, validity and replicability of their results.[15]

Most evaluations of generated symbolic music, music in a note format such as MIDI, used human listeners. Some followed a musical Turing test, in which listeners say whether a piece was composed by a human or a computer. Yang and Lerch noted that many such studies mixed two questions: whether a piece sounds good, and whether a human wrote it. They also listed the variables that make such tests complex: the choice and rendering of the audio examples, the listening room, the choice of listeners and the wording of the questions. Most of the studies that they reviewed ignored factors of the listeners themselves, such as their level of expertise.[15]

As an objective addition, Yang and Lerch proposed measures computed from MIDI files. They extract pitch features, such as the number of different pitches and a histogram of pitch classes, and rhythm features, such as note lengths and the average time between note onsets. For each feature, they compute the distances between pieces within one set (intra-set distances) and between the generated set and the training set (inter-set distances). Two measures, the Kullback-Leibler divergence and the overlapping area of the two smoothed distributions, then compare the distribution of distances within the training set with the distribution of distances between the two sets. The mean of the intra-set distances shows how diverse the pieces of one set are.[15]

For audio, Kevin Kilgour and colleagues at Google proposed the Fréchet Audio Distance (FAD) in 2019. It compares statistics of embeddings, which are feature vectors computed by a trained audio classifier called VGGish, between a set of test clips and a large reference set of studio-recorded music, with no need for a matching original. In their test, FAD had a correlation of 0.52 with the human preference rankings, and the signal-to-distortion ratio had 0.39. FAD was designed for music enhancement and is adapted from a measure for generated images.[14]

## See also

- [[Seeded randomness|Background/Seeded randomness]]
- [[Loudness perception|Background/Loudness perception]]
- [[Aliasing|Background/Aliasing]]
- [[Dynamics processing|Background/Dynamics processing]]
- [[Measuring generated music|Background/Measuring generated music]]
- [[Learning taste from choices|Background/Learning taste from choices]]

## References

1. ["Recommendation ITU-R BS.1116-3: Methods for the subjective assessment of small impairments in audio systems"](https://www.itu.int/dms_pubrec/itu-r/rec/bs/R-REC-BS.1116-3-201502-I!!PDF-E.pdf). *International Telecommunication Union*. February 2015. Retrieved December 19, 2026.
2. ["Recommendation ITU-R BS.1534-3: Method for the subjective assessment of intermediate quality level of audio systems"](https://www.itu.int/dms_pubrec/itu-r/rec/bs/R-REC-BS.1534-3-201510-I!!PDF-E.pdf). *International Telecommunication Union*. October 2015. Retrieved December 19, 2026.
3. ["Speech Perception 11: Categorical perception"](http://www.acsu.buffalo.edu/~jsawusch/PSY719/CatPer.pdf). *University at Buffalo, PSY 719 course notes*. October 5, 2011. Retrieved December 19, 2026.
4. Munson, W. A.; Gardner, Mark B. (1950). ["Standardizing Auditory Tests"](https://doi.org/10.1121/1.1917190). *Journal of the Acoustical Society of America*. 22 (5 Supplement): 675. doi:10.1121/1.1917190.
5. Clark, David (May 1981). [Convention paper 1771](https://secure.aes.org/forum/pubs/conventions/?elib=11982). *69th Convention of the Audio Engineering Society*. Retrieved December 19, 2026.
6. ["High-Resolution Subjective Testing Using a Double-Blind Comparator"](https://secure.aes.org/forum/pubs/journal/?elib=3839). *Journal of the Audio Engineering Society*. 30 (5): 330–338. May 1982. Retrieved December 19, 2026.
7. Clark, David; Leventhal, Les. ["The Highs & Lows of Double-Blind Testing", page 6](https://stereophile.com/content/highs-lows-double-blind-testing-page-6). *Stereophile*. Retrieved December 19, 2026.
8. ["One- and Two-Tailed Tests"](https://onlinestatbook.com/chapter9/tails.html). *Online Statistics Education*. Retrieved December 19, 2026.
9. Lane, David M. ["Significance Testing"](https://onlinestatbook.com/2/logic_of_hypothesis_testing/significance.html). *Online Statistics Education*. Retrieved December 19, 2026.
10. Leventhal, Les (1986). ["Type 1 and Type 2 Errors in the Statistical Analysis of Listening Tests"](https://secure.aes.org/forum/pubs/journal/?elib=5265). *Journal of the Audio Engineering Society*. 34 (6): 437–453.
11. Lane, David M. ["Type I and II Errors"](https://onlinestatbook.com/2/logic_of_hypothesis_testing/errors.html). *Online Statistics Education*. Retrieved December 19, 2026.
12. Lane, David M. ["Misconceptions"](https://onlinestatbook.com/2/logic_of_hypothesis_testing/misconceptions.html). *Online Statistics Education*. Retrieved December 19, 2026.
13. ["People can hear the difference in high resolution audio, study finds"](https://c4dm.eecs.qmul.ac.uk/news/2016-06-29.Hi-Res-Audio_Meta-Analysis/). *Centre for Digital Music, Queen Mary University of London*. June 29, 2016. Retrieved December 19, 2026.
14. Kilgour, K.; Zuluaga, M.; Roblek, D.; et al. (2019). ["Fréchet Audio Distance: A Reference-Free Metric for Evaluating Music Enhancement Algorithms"](https://www.isca-archive.org/interspeech_2019/kilgour19_interspeech.html). *Proceedings of Interspeech 2019*: 2350–2354. doi:10.21437/Interspeech.2019-2219.
15. Yang, L.; Lerch, A. (2018). ["On the evaluation of generative models in music"](https://musicinformatics.gatech.edu/wp-content_nondefault/uploads/2018/11/postprint.pdf). *Neural Computing and Applications* (accepted manuscript). doi:10.1007/s00521-018-3849-7.
