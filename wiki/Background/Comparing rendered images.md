# Comparing rendered images

---

**Comparing rendered images** is a way to test graphics software: a program draws a known scene, and a tool compares the picture with an approved earlier one, called a reference, a baseline or a golden image. If the two differ too much, the test fails and a person looks at the pair. The method finds faults that no check of the data can see, such as a missing texture, a hole in a mesh or a shadow in the wrong place.

The hard part is to choose what counts as different. An exact comparison fails on harmless changes in a few pixels, while a loose one lets real faults pass. An average over the whole picture hides a small but serious change, so tools also look at single regions. Newer measures try to predict what a person would notice. The scene itself has to be repeatable, with a fixed camera, a fixed random seed and fixed time, or two runs can differ.

**Contents**

- 1 Workflow
- 2 Repeatable pictures
- 3 Measures
  - 3.1 Exact comparison
  - 3.2 Pixel differences
  - 3.3 Structural similarity
  - 3.4 FLIP
- 4 Limits and regions
- 5 Reference sets
- 6 Checks without a reference
- 7 See also
- 8 References

## Workflow

A test of this kind has four steps. It draws the scene, compares the picture with the reference, shows a person each pair that failed, and stores the person's decision. For the third step, the screenshot tool in Unreal Engine shows the reference, the new picture and a picture of the difference side by side, with a slider that blends the first two.[1]

Skia is an open-source drawing library that Chrome and Android use.[2] It is tested in this way with a web application called Gold. Each change to Skia produces more than 500,000 pictures over a range of operating systems, processors and drawing methods. Pictures that nobody has judged yet are listed with the changes that may have caused them, and a person marks each one as positive or negative.[3]

## Repeatable pictures

Unreal's tool can turn off the effects that add noise from frame to frame: anti-aliasing, motion blur, screen-space reflections, automatic exposure and contact shadows. Even so, its default tolerance is low rather than zero, because temporal anti-aliasing changes the pixels a little each time.[1]

Anything that moves or uses chance, such as particles, wind and water, needs a fixed clock and a fixed seed. Godot can run with a fixed number of frames per second that is not tied to real time.[4] Its particle systems can use the same seed in every run.[5] Work on other threads is another source of change, since a mesh that arrives one frame later is missing from the picture. Waiting until all loading has ended removes this difference, while a wait of a set number of seconds can still be too short.

The graphics driver matters as well. The Vulkan standard says of itself that it is not pixel exact. It does not promise the same picture from two different implementations, and asks for exact matches only in some cases within one implementation.[6] A reference from a graphics card and a new picture from a [[software Vulkan driver|Background/Software Vulkan drivers]] can therefore differ even when nothing is wrong.

## Measures

### Exact comparison

The strictest test asks whether the two pictures hold the same pixels. A hash, a short number computed from all the pixels, answers this without a look at the reference itself. The guide for the graphics tests of the Chrome browser describes this method with Gold: the hash of the new picture must be in a list of approved ones. The list can hold several pictures for one test, for tests that give a few versions that look the same. The guide calls this simpler and less open to error than a fuzzy comparison, which can let a wrong picture pass. A few noisy tests turn on an inexact match instead, which allows small differences from an approved picture, and Gold still records every picture that passed this way.[7]

### Pixel differences

A simple measure takes the difference of each pixel, squares it, averages the squares over the picture and takes the root. This is the root mean square error. A result of zero means that the pictures are the same. It is quick and easy to explain, but it treats all pixels alike and knows nothing about sight.

Its weak point is the average. If one percent of the pixels change from black to white and the rest stay the same, the average of the squares is 0.01 and the error is 0.1 on a scale from 0 to 1. A change of 0.1 in every pixel, such as a slightly brighter sky, gives the same number. A missing character far away can score lower than a cloud that moved.

Pictures can be made smaller before the comparison, with each new pixel as the average of a block of old ones. This weakens the noise of single pixels and small shifts of edges. It weakens thin lines and small holes in the same way, so the size limits how small a fault the test can find.

### Structural similarity

Zhou Wang, Alan Bovik, Hamid Sheikh and Eero Simoncelli proposed another measure in 2004, the structural similarity index, or SSIM. Older methods measure how visible the errors are. SSIM starts from the idea that human sight is highly adapted to find structure, and it measures how much structure was lost. It compares the brightness, the contrast and the pattern of the two pictures in a small window of 11 by 11 pixels, moves the window over the whole picture and averages the results. A result of 1 means that the pictures are the same.[8]

The paper shows why this matters with five damaged versions of one photograph that all have the same mean squared error. The versions with changed contrast or brightness still look good and score up to 0.99, while blurred and blocky ones score about 0.7.[8] The authors tested the index against the judgment of people on pictures compressed with JPEG and JPEG 2000, and not on renderings.[8]

### FLIP

FLIP was made for renderings, by researchers at NVIDIA, Lund University and the Rochester Institute of Technology, and was published in 2020. It builds a map of the differences that a person would see when the two pictures are shown in turn. The authors report that it did better than a wide range of other measures, in their own look at more than a thousand pairs of pictures and in a user study.[9] The tool is open source under a BSD license and runs from the command line or from Python and C++.[10]

FLIP itself is not exact between systems. Its authors note that the Python version gives slightly different maps on different operating systems, while the averages agree to six decimal places in their tests.[11]

## Limits and regions

A limit has to lie between the noise of an unchanged scene and the smallest fault that matters. It can be found by measurement: the same scene is drawn several times with no change, and then with a known fault added. The noise is not the same in each scene. A view of moving water can vary more than a view of a bare wall, so a limit that fits one can be too wide or too narrow for the other.

Unreal uses two limits at once. The global error is the total for the whole picture, and the local error looks at a smaller part of it. A separate tolerance says how far a pixel may differ and still count as the same. It can be set for each color channel, and for very dark and very bright pixels.[1] With a limit for each region, a change in one place cannot disappear in the average of the whole picture.

## Reference sets

References grow old. Each wanted change of the look makes some of them wrong, and each must then be approved again. Unreal keeps a separate set for each platform, graphics interface and shader level, and can store alternatives when more than one picture is correct.[1] Gold keeps its references outside the code repository but in step with its history, and it lets a person ignore the results of the affected systems for some hours while new references are approved.[3]

The approval gives a reference its value. If the references are replaced automatically after each change, a fault becomes part of the reference, and the test can no longer find it.

## Checks without a reference

Some faults can be found in a single picture. If the sky is drawn in a color that nothing else uses, such as pure magenta, then any pixel of that color in a closed cave is a hole in the walls. A picture that is almost black or almost white on average can point to broken light. Two frames of a still scene that differ show flicker. Such checks need no approved picture, so they also work in worlds that are generated from any seed, where nobody could approve a reference for each place. Many of them stay valid when the look changes on purpose.

A second way is to draw the same scene twice with a change that should not matter, and to compare the two pictures with each other. Alastair Donaldson and colleagues used it in 2017 on shader compilers, the programs that translate the code of a shader for a graphics card. They changed shaders in ways that should not change the picture, and found more than 60 separate faults on 17 combinations of graphics card and driver. An exact comparison was of no use to them, because rounding changes with the order of the calculations. They compared the histograms of the two pictures, which count how often each color value appears, and looked only at pairs above a limit. Most false alarms came from shaders whose results depend heavily on rounding.[12] [[Property-based testing|Background/Property-based testing]] describes the idea, which is known as metamorphic testing.

## See also

- [[Automated testing of 3D games|Background/Automated testing of 3D games]]
- [[Deterministic replays|Background/Deterministic replays]]
- [[Shadow maps|Background/Shadow maps]]

## References

1. ["Screenshot Comparison Tool"](https://dev.epicgames.com/documentation/en-us/unreal-engine/screenshot-comparison-tool-in-unreal-engine). *Unreal Engine documentation*. Epic Games. Retrieved December 25, 2026.
2. ["About Skia"](https://skia.org/about/). *Skia*. Google. Retrieved December 25, 2026.
3. ["Skia Gold"](https://skia.org/docs/dev/testing/skiagold/). *Skia documentation*. Google. Retrieved December 25, 2026.
4. ["Command line tutorial"](https://docs.godotengine.org/en/stable/tutorials/editor/command_line_tutorial.html). *Godot Engine documentation*. Read from its source in the godot-docs repository, branch 4.7. Retrieved December 25, 2026.
5. ["GPUParticles3D.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/GPUParticles3D.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.
6. ["Invariance"](https://docs.vulkan.org/spec/latest/appendices/invariance.html). *Vulkan Specification*. Khronos Group. Retrieved December 25, 2026.
7. ["GPU Pixel Testing With Gold"](https://github.com/chromium/chromium/blob/main/docs/gpu/gpu_pixel_testing_with_gold.md). *Chromium documentation*. GitHub. Retrieved December 26, 2026.
8. Wang, Zhou; Bovik, Alan C.; Sheikh, Hamid R.; et al. (2004). ["Image Quality Assessment: From Error Visibility to Structural Similarity"](https://www.cns.nyu.edu/pub/lcv/wang03-preprint.pdf). *IEEE Transactions on Image Processing*. 13 (4): 600–612. Authors' copy at New York University. Retrieved December 26, 2026.
9. ["FLIP: A Difference Evaluator for Alternating Images"](https://research.nvidia.com/publication/2020-07_FLIP). *NVIDIA Research*. July 13, 2020. Retrieved December 25, 2026.
10. ["README"](https://github.com/NVlabs/flip/blob/main/README.md). *FLIP*. GitHub. Retrieved December 25, 2026.
11. ["A note about precision"](https://github.com/NVlabs/flip/blob/main/misc/precision.md). *FLIP*. GitHub. Retrieved December 25, 2026.
12. Donaldson, Alastair F.; Evrard, Hugues; Lascu, Andrei; et al. (2017). ["Automated testing of graphics shader compilers"](https://www.doc.ic.ac.uk/~afd/papers/2017/OOPSLA.pdf). *Proceedings of the ACM on Programming Languages*. 1 (OOPSLA). Authors' copy at Imperial College London. Retrieved December 26, 2026.

*Categories: Software testing | Computer graphics | Image processing*
