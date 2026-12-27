# Uses of procedural generation

---

**Uses of procedural generation** reach far beyond games. Film studios grow forests that no artist could place by hand, city planners draw whole districts from rules, and engineers let a program shape brackets for spacecraft. Biologists generate nerve cells, physicists generate rock with the right pores, and test writers generate exam questions. Makers of artificial intelligence use generators too, because a generator can supply endless labeled training scenes.

The reasons repeat across fields. A generator is chosen where the count is too large for hand work, where many variants must be compared, where real examples are scarce or private, or where a program must be tested on cases that nobody thought of. The limits repeat too. People still set the goals, throw out bad results and finish the work.

**Contents**

- 1 Film and animation
- 2 Cities and buildings
- 3 Engineering
- 4 Art
- 5 Science
- 6 Medicine
- 7 Training data for machines
- 8 Software testing
- 9 Education
- 10 See also
- 11 References

## Film and animation

For the film Zootopia, Walt Disney Animation Studios built its plants with a procedural tool of its own, called Bonsai. The studio reported 41 species of bushes and plants with variants, 156 sets, and more than 7.7 million trees in test shots.[1] Trees that stood still were copies of a few originals. Rain forest trees had branches of their own but shared their leaves. Artists could take hold of curves to bend the branches of an important tree, and the twigs and leaves followed.[1] The authors describe the aim as variation with control over the language of shapes. The methods for plants are described in [[Procedural plants|Background/Procedural plants]].

## Cities and buildings

CGA shape, a grammar for buildings by Pascal Müller and others, was presented in 2006. Its rules work on simple volumes and add geometric detail to the shell of a building, and its authors rebuilt the Roman city of Pompeii with it on the computer.[2] The grammar lives on in ArcGIS CityEngine, a program for city planning, architecture, entertainment and simulation. There a street network is divided into lots, and rules turn each lot into a building. When a street gets wider, the buildings beside it are made again.[3] The makers note that rules pay off for many similar objects or many versions, and that a unique object such as a landmark is best modeled by hand.[3]

Generators also lay out the inside. The Living, a studio of Autodesk, planned an office in Toronto with a model of 45 numbers that set the places of 15 work areas. A genetic algorithm made 10,000 plans in about five days on one laptop and scored each on six goals, among them daylight, views and the wish of teams to sit near each other.[4] The team wrote that beauty could not be scored and had to be judged afterward, and that the plans needed much more design work before they could be built.[4]

## Engineering

At NASA's Goddard Space Flight Center, engineer Ryan McClelland uses commercial software that evolves the shape of a part. A designer marks where the part must attach and which spaces must stay free, and the program fills in the structure. NASA reported in 2023 that such parts can weigh up to two-thirds less, and that a design can take as little as an hour or two. McClelland reported stress factors almost ten times lower than in parts made by a human expert.[5] McClelland also said that the algorithms need a human eye, since left alone they can make a structure too thin.[5]

## Art

Artists were early users. Vera Molnár worked from 1959 with what the artist called an imaginary machine, a set of rules followed by hand, and got access to a real computer in 1968.[6] Harold Cohen, a painter, began a program named AARON in the late 1960s. It drew with plotters and painting machines that Cohen built, and the Whitney Museum showed it in 2024.[7] Sol LeWitt wrote wall drawings as instructions for other people to carry out, and stated in 1967 that the idea becomes a machine that makes the art.[6] Music has a history of its own, told in [[Algorithmic composition|Background/Algorithmic composition]].

## Science

Lida Kanari and others at the Blue Brain Project of EPFL published a method in 2022 that generates the branching trees of nerve cells of the cortex. It reads the shape of a few real cells as a description from topology and grows new cells that fit it. The authors report that the generated trees were statistically similar to real ones in shape, electrical behavior and connections.[8] EPFL reported ten million cells in a few hours.[9]

In studies of flow through rock, the pore space can be generated in two steps. Random noise is smoothed with a kernel, and each point becomes solid or empty by the side of a threshold on which it falls. The kernel and the threshold control the shape of the pores and how they connect, and the method has made a pore space with properties similar to a sample of Berea sandstone.[10] It is the same recipe as [[noise|Background/Noise for terrain and placement]] cut at a level, which games use for caves.

## Medicine

Real scans are expensive and private, some diseases are rare, and marking every pixel of an image by hand is hard. Authors at the U.S. Food and Drug Administration describe two kinds of digital body: those traced from scans of patients, and those built from knowledge of the body. One generated model of the breast has skin, vessels, ducts and fat.[11] A computer trial named VICTRE used such models and reproduced the result of a clinical study. The authors list the gap in realism and invented findings among the risks, and write that the main proof for a medical device should still come from real patients.[11]

## Training data for machines

A generated scene comes with perfect labels, because the program knows where everything is. Infinigen, by a group at Princeton University, makes natural scenes from rules alone, with 182 generators for plants, animals, ground and weather.[12] ProcTHOR generated 10,000 houses to train programs that move through rooms. They could find objects in rooms that they had never seen, and in general did better the more houses they had. In copies of real homes made from scans, one such program succeeded in only 9 percent of its tries, and in 53 percent after more training there.[13] Karl Cobbe and others showed in 2020 how much variety this takes. In 16 small games, their agents fitted themselves too closely to small sets of levels in almost all cases. It took as many as 10,000 levels before they did as well on new levels as on known ones.[14]

## Software testing

Csmith, a program by Xuejun Yang and others at the University of Utah, writes random programs in the language C. Each program is compiled by several compilers, and when the results disagree, at least one compiler is wrong. In three years it found more than 325 faults, and every compiler tested both crashed and silently made wrong code on some valid programs.[15] The hard part was to write only programs whose meaning is defined, because the C standard leaves more than 190 kinds of behavior undefined.[15] [[Property-based testing|Background/Property-based testing]] applies the idea to ordinary code.

## Education

Teachers and test makers use templates that turn one question into many. In automatic item generation, experts write an item model, a question with slots, and a program fills the slots. A review of 2023 traces the idea to the 1960s and notes that almost all of the work was still experimental.[16]

Language models have widened this. For the Duolingo English Test, Yigal Attali and others had a model write reading passages with questions. From a sample of 789 passages that passed automatic filters, human reviewers kept 454, or 58 percent.[17] A review of 60 studies that used language models found that language learning was the most common subject, with 24 studies, and that only ten of the papers mentioned the word validity at all. Its authors ask for subject experts at every stage.[18]

## See also

- [[Procedural generation|Background/Procedural generation]]
- [[Constraint-based generation|Background/Constraint-based generation]]
- [[Measuring variety|Background/Measuring variety]]
- [[2D level generation|Background/2D level generation]]

## References

1. Keim, H.; Simmons, M.; Teece, D.; et al. (2016). ["Art-Directable Procedural Vegetation in Disney's Zootopia"](https://media.disneyanimation.com/uploads/production/publication_asset/135/asset/vegetation2016_v9.pdf). *SIGGRAPH '16*. doi:10.1145/2897839.2927469.
2. Müller, P.; Wonka, P.; Haegler, S.; et al. (2006). ["Procedural modeling of buildings"](https://history.siggraph.org/?p=113547). *ACM SIGGRAPH History Archives*. Retrieved December 27, 2026.
3. ["Introduction to CityEngine"](https://doc.arcgis.com/en/cityengine/latest/get-started/get-started-about-cityengine.htm). *ArcGIS CityEngine documentation*. Esri. Retrieved December 27, 2026.
4. Nagy, D.; Lau, D.; Locke, J.; et al. ["Project Discover: An Application of Generative Design for Architectural Space Planning"](https://research.autodesk.com/app/uploads/2023/03/project-discover-an-application.pdf_recXlggwMF7WwIj7i.pdf). Autodesk Research. Retrieved December 27, 2026.
5. Hille, Karl B. (February 9, 2023). ["NASA Turns to AI to Design Mission Hardware"](https://www.nasa.gov/technology/nasa-turns-to-ai-to-design-mission-hardware/). *NASA*. Retrieved December 27, 2026.
6. Thelot, Ruby (2025). ["Art Making Machines"](https://infiniteimages.toledomuseum.org/?p=47). *Infinite Images*. Toledo Museum of Art. Retrieved December 27, 2026.
7. ["Harold Cohen: AARON"](https://whitney.org/exhibitions/harold-cohen-aaron). *Whitney Museum of American Art*. 2024. Retrieved December 27, 2026.
8. Kanari, L.; Dictus, H.; Chalimourda, A.; et al. (2022). ["Computational synthesis of cortical dendritic morphologies"](https://infoscience.epfl.ch/items/280020af-78fd-4725-b488-8d76adf32e35). *Cell Reports*. 39 (1): 110586. doi:10.1016/j.celrep.2022.110586.
9. Mullins, Kate (April 6, 2022). ["Blue Brain builds neurons with mathematics"](https://actu.epfl.ch/news/blue-brain-builds-neurons-with-mathematics). *EPFL*. Retrieved December 27, 2026.
10. ["Stochastic generation of explicit pore structures by thresholding Gaussian random fields"](https://www.osti.gov/biblio/22382142). *Journal of Computational Physics*. 277. Abstract at the U.S. Office of Scientific and Technical Information. Retrieved December 27, 2026.
11. Sizikova, E.; Badal, A.; Delfino, J. G.; et al. (2024). ["Synthetic Data in Radiological Imaging: Current State and Future Outlook"](https://arxiv.org/html/2407.01561v1). Preprint by authors at the U.S. Food and Drug Administration. Retrieved December 27, 2026.
12. Raistrick, A.; Lipson, L.; Ma, Z.; et al. (2023). ["Infinite Photorealistic Worlds Using Procedural Generation"](https://openaccess.thecvf.com/content/CVPR2023/html/Raistrick_Infinite_Photorealistic_Worlds_Using_Procedural_Generation_CVPR_2023_paper.html). *CVPR 2023*: 12630–12641.
13. Deitke, M.; VanderBilt, E.; Herrasti, A.; et al. (2022). ["ProcTHOR: Large-Scale Embodied AI Using Procedural Generation"](https://proceedings.neurips.cc/paper_files/paper/2022/hash/27c546ab1e4f1d7d638e6a8dfbad9a07-Abstract.html). *Advances in Neural Information Processing Systems*. Retrieved December 27, 2026.
14. Cobbe, K.; Hesse, C.; Hilton, J.; et al. (2020). ["Leveraging Procedural Generation to Benchmark Reinforcement Learning"](https://proceedings.mlr.press/v119/cobbe20a.html). *Proceedings of the 37th International Conference on Machine Learning*. 119: 2048–2056.
15. Yang, X.; Chen, Y.; Eide, E.; et al. (2011). ["Finding and Understanding Bugs in C Compilers"](https://www-old.cs.utah.edu/~regehr/papers/pldi11-preprint.pdf). *PLDI 2011*. Retrieved December 27, 2026.
16. Circi, R.; Hicks, J.; Sikali, E. (2023). ["Automatic item generation: foundations and machine learning-based approaches for assessments"](https://doi.org/10.3389/feduc.2023.858273). *Frontiers in Education*. 8: 858273. doi:10.3389/feduc.2023.858273.
17. Attali, Y.; Runge, A.; LaFlair, G. T.; et al. (2022). ["The interactive reading task: Transformer-based automatic item generation"](https://pmc.ncbi.nlm.nih.gov/articles/PMC9354894/). *Frontiers in Artificial Intelligence*. 5: 903077. doi:10.3389/frai.2022.903077.
18. Tan, B.; Armoush, N.; Mazzullo, E.; et al. (2025). ["A review of automatic item generation techniques leveraging large language models"](https://files.eric.ed.gov/fulltext/EJ1476463.pdf). *International Journal of Assessment Tools in Education*. 12 (2): 317–340. doi:10.21449/ijate.1602294.
