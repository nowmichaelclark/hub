# Sounds from physics

---

In game audio, **sounds from physics** are the impact, rolling and sliding sounds that a game plays when its physics engine reports that two bodies touch. The engine says which bodies met, where, and how fast they moved. The audio code turns those numbers into a choice of sound, a volume and a pitch, or into the controls of a synthesis model. The same falling crate can then sound different each time, because each fall is different.

Research on the subject grew around 2000 and 2001, when papers drove modal models of struck, scraped and rolled objects from simulated contact forces, and a perception study found that the rate of decay is a strong cue to material. Most games still play recorded samples. They pick the sample from a table of material pairs and from the strength of the hit, and they keep looping sounds running while a contact rolls or slides. A common problem is the number of contacts. A physics engine reports every small touch, and a ragdoll or a pile of debris can produce more contacts than the player can hear, so the audio code limits, delays or drops most of them.

| **Sounds from physics** | |
|---|---|
| Field | Game audio; procedural sound |
| Inputs | Relative velocity; impulse; mass; materials of both surfaces |
| Contact kinds | Impact; sliding; rolling |
| Early research | FoleyAutomatic, 2001 |
| Material cue | Rate of decay |
| Engine hooks | Jolt ContactListener; Unity OnCollisionEnter |
| Limits | Playback limits; retrigger time; priority |

**Contents**

- 1 Definition
- 2 History
- 3 Contact events
- 4 Impact strength
- 5 Material pairs
- 6 Rolling and sliding
- 7 Limiting contacts
- 8 See also
- 9 References

## Definition

A physics-driven sound starts with a contact event. A rigid-body engine detects that two shapes overlap or touch, and it reports the pair of bodies, the points of contact and the velocities of the bodies. Unity, for example, gives the relative linear velocity of the two objects, and its own example plays a sound in its collision callback only when the size of that velocity is above two.[1] The audio system then maps such values to the parameters of a sound. Three kinds of contact need different treatment: a short impact, a sliding or scraping contact that lasts, and a rolling contact that also lasts.[2]

The mapping can drive a recorded sample or a synthesis model. In modal synthesis, an object is a bank of damped resonators, one for each mode of vibration, each with its own frequency and decay rate, and the contact force excites them.[2] This is one method of [[procedural sound effects|Background/Procedural sound effects]], and the same modal idea describes the ring of [[struck metal|Background/Bells and struck metal]].

## History

Two early papers took on the problem from different sides. O'Brien, Cook and Essl analyzed the surface motion of deformable simulated objects to compute the pressure waves that the motion sends to a listener.[3] Kees van den Doel, Paul Kry and Dinesh Pai presented FoleyAutomatic in 2001, which made contact sounds in real time from 3D models with modal models. Their simulation ran at video rates, which are slow next to audio rates, so they modeled the contact forces that drive the modes at audio rate.[4] Their system, written in Java, could run about 800 modes at 44,100 hertz on a 900 MHz Pentium III, enough for about ten fairly complex objects.[2]

A study by Roberta Klatzky, Pai and Eric Krotkov in the journal *Presence* asked listeners to judge the material of struck objects from synthetic sounds. The decay parameter, which the authors take to depend on the internal damping of the material and not on its shape, was the strongest cue. In their similarity judgments it counted about twice as much as frequency, and listeners placed rubber and wood at fast decay and glass and steel at slow decay.[5] The authors concluded that a model of material with that single parameter is enough for many tasks, such as noticing a change of material or sorting sounds into material classes.[5]

Dylan Menzies built the C++ library Phya to connect physics engines to such models. In a 2007 review he wrote that industry had been slow to take it up, and he named the low priority of audio and the fragile links to physics engines among the reasons.[6] A 2010 article in the Designing Sound series Audio Implementation Greats said that the industry still relied mainly on sample playback.[7] Brandon Lloyd and Nikunj Raghuvanshi of Microsoft later made modal models from recorded impacts, so that a console game could make many variants of one hit with less memory than many clips. They used the method in the Xbox 360 game *Crackdown 2*.[8]

## Contact events

Jolt Physics reports contacts through a ContactListener class with four callbacks. OnContactValidate runs before a contact is accepted and can reject it. OnContactAdded runs when a new contact point appears, OnContactPersisted runs when a contact from the last step is still there, and OnContactRemoved runs when it has gone.[9] The callbacks can run on several threads at once while the bodies are locked, so they may only read body state, and the use of a locking interface inside them deadlocks the simulation.[9] OnContactRemoved gets only the identifiers of the two sub-shapes, and the body may already be destroyed, so the documentation suggests that code cache what it needs in the earlier callbacks or record the removal and handle it after the physics update.[9]

Timing matters for impact strength. When OnContactAdded runs, the solver has not yet worked out the impulse, but the velocities are still those from before the collision.[9] Jolt offers a helper, EstimateCollisionResponse, that estimates the contact impulses and the new velocities, and its documentation names sound and particle effects as uses. The estimate holds for a pair of bodies, but the documentation warns that it is not accurate when more than two bodies collide at the same time.[10] Unity, by contrast, reports the total impulse of a contact pair after the collision is resolved; it sums the impulses at all contact points, and the documentation divides by the fixed time step to get a force.[11] Godot added Jolt as an alternative to its own Godot Physics engine in version 4.4.[12]

## Impact strength

The plainest mapping turns speed into loudness, but speed alone can mislead. Sean Soraghan, a former software developer at Audiokinetic, the maker of the Wwise audio engine, explains that a light object moving fast would then sound as loud as a heavy one on a hard floor. His Unreal example uses momentum, the product of mass and velocity, weighted by density, so that lighter and softer objects give lower values of the impact parameter.[13] He also weights the value by how directly the object hits: the dot product of its velocity with the direction to the hit point is near one for a head-on hit and low for a glancing or rolling one.[13]

A physical model gives the same intuition in formulas. Menzies models each impact as a single pulse. Its length is `T = pi * sqrt(m/k)` and its size is `A = v * sqrt(m/k)`, where `m` is the effective mass, `k` the combined stiffness of the two surfaces and `v` the relative speed along the contact normal. He writes that it is adequate to take the stiffness of the softer surface as the combined value, so a soft body gives a longer pulse.[6] In practice he gives designers a linear breakpoint map with an upper limit. Stiffness that rises as the surfaces press further together makes stronger hits shorter, and secondary hits follow a random process that grows likelier with the size of the impact.[6] FoleyAutomatic also found that the exact shape of the force pulse matters little, and that its duration carries most of the sense of hardness.[2]

Sample-based games set thresholds instead. In the destruction system of *Red Faction: Guerrilla*, audio designers chose energy thresholds that picked a large, medium or small sound for each material, from the mass and velocity of the event. The velocity of the debris also set how much the volume was attenuated.[14] *Star Wars: The Force Unleashed* used size and weight thresholds that moved an impact between small, medium and large slots.[7]

## Material pairs

The sound of a contact depends on both surfaces. Jolt lets each part of a shape carry a PhysicsMaterial, and its documentation invites games to subclass it with their own data, noting that the two materials in a contact could choose the sound or particle effect.[15] Unreal Engine 5 supports 62 surface types by default, each with a label that the project chooses.[16]

*Star Wars: The Force Unleashed* kept its impacts in a spreadsheet matrix, with materials along the top and down the side, and each cell named the sound for that source and destination. One impact could play a source layer, a destination layer and a combined layer, as for a metal barrel landing on dirt.[7] The team reduced more than 300 material types of its fracture middleware to about 30 sound materials, and the matrix was extended to the body falls of player and enemy characters, which Havok Physics and NaturalMotion's Euphoria simulated.[7] *Red Faction: Guerrilla* also cut its materials to a few core groups, so that all metal counted as steel and rock counted as concrete. Its sound assets were named by material, shape, size and event, as in a small solid concrete roll.[14]

Contact also changes the resonance itself. Menzies notes that a cup resting on a table rings less when struck. Phya adds up the damping of all surfaces that touch a resonator to model this.[6]

## Rolling and sliding

Lasting contacts need a sound that lasts. FoleyAutomatic models scraping like a phonograph needle that reads a surface profile: it plays a table of fractal noise at a rate that follows the contact speed, sets the roughness by the fractal dimension, and scales the loudness with the square root of speed times normal force.[2] Rolling uses the same model with an added low-pass filter, because only the coarse features of the surface reach the sound. The authors found that rolling couples more strongly to the modes than sliding does.[2] Phya also uses the tangential speed as the speed of the needle. It treats rolling as a less bright form of sliding, with a low-pass filter set by the slip speed and an excitation scaled by the normal force.[6] For repeated rolling, Phya can make surfaces from random generators that can be indexed, so that the same patch of surface always sounds the same.[6] These generators are a form of [[seeded randomness|Background/Seeded randomness]].

With samples, a loop stands in for the surface. A CRI Middleware example for Unity starts a looped scrape on the first frame of contact and sets a flag so that later frames do not restart it. Each frame it turns the speed of a rolling ball into an intensity from zero to one, which drives the volume curves of layered loops, and it stops the loop when contact ends. The article also shapes the sound with a pitch control and a low-cut filter.[17] In Jolt the same pattern fits OnContactAdded, OnContactPersisted and OnContactRemoved. When a body falls asleep, all its contacts with other bodies receive OnContactRemoved, so a loop tied to those callbacks also stops at rest.[9] Soraghan reports that the stream of collisions from a rolling object first sounded poor as impacts. He suggests turning impacts off on the ground, or using a rolling model such as the SoundSeed Grain plug-in.[13]

## Limiting contacts

A physics engine reports far more contacts than a player needs to hear. For bodies that use its discrete collision detection, Jolt sends at most one Added, Persisted or Removed call for each pair of bodies and sub-shapes in each collision step, and only awake bodies report contacts.[9] A ragdoll, however, is a set of bodies joined by constraints, which the Jolt documentation describes as owned by an object such as a ragdoll. Bodies go to sleep only when every body in their island, a group of bodies linked by contacts or constraints, has come to rest.[18] Because callbacks come for each pair of bodies,[9] each limb of a falling ragdoll that strikes the ground reports its own contact, and an [[active ragdoll|Background/Active ragdolls]] that keeps moving keeps its island awake.[18]

Games handle the flood at several levels. Soraghan limits each object to one triggered sound per interval and adds a random offset to the interval each time, so that repeated hits do not sound mechanical.[13] Unreal's sound concurrency settings cap the number of sounds in a group, can apply the cap to each owning actor, and choose what happens at the cap: refuse the new sound, or stop the oldest, farthest, quietest or lowest-priority one. A retrigger time sets the wait between sounds, a volume scale ducks older sounds in the default mode, and a release time fades out a stolen voice.[19] Mathieu Jean of Audiokinetic describes playback limits that stop sounds from starting when enough of a type already play, set on objects in the sound hierarchy, on busses or globally, with a priority offset that cuts the farthest sounds first. He gives the example that a player does not need to hear 100 footsteps to know that a crowd is near.[20] These are forms of a [[voice budget|Background/Voice budget]].

Game teams report the same need. The *Red Faction: Guerrilla* team used voice limits so that destruction sounds did not swamp the mix,[14] and the team of *The Force Unleashed* found that priority was essential to control the number of instances of a sound cue.[7] Phya limits the level where it makes the excitation and adds a final [[limiter|Background/Dynamics processing]] with a look-ahead of one audio block, typically 128 samples, which can guarantee a ceiling.[6]

## See also

- [[Plush squish and secondary motion|Background/Plush squish and secondary motion]]
- [[Real-time audio programming|Background/Real-time audio programming]]
- [[Sample-accurate scheduling|Background/Sample-accurate scheduling]]
- [[Loudness perception|Background/Loudness perception]]

## References

1. ["Collision.relativeVelocity"](https://docs.unity.com/en-us/engine/6000.6/script-reference/unityengine/collision/relativevelocity). *Unity 6 Scripting Reference*. Unity Technologies. Retrieved December 19, 2026.
2. van den Doel, Kees; Kry, Paul G.; Pai, Dinesh K. (2001). ["FoleyAutomatic: Physically-based Sound Effects for Interactive Simulation and Animation"](https://www.cs.mcgill.ca/~kry/pubs/foleyautomatic/foleyautomatic.pdf). University of British Columbia. Retrieved December 19, 2026.
3. ["Synthesizing sounds from physically based motion"](https://history.siggraph.org/?p=116950). *SIGGRAPH History Archives*. ACM SIGGRAPH. Retrieved December 19, 2026.
4. ["FoleyAutomatic: physically-based sound effects for interactive simulation and animation"](https://history.siggraph.org/?p=116951). *SIGGRAPH History Archives*. ACM SIGGRAPH. Retrieved December 19, 2026.
5. Klatzky, Roberta L.; Pai, Dinesh K.; Krotkov, Eric P. (2000). ["Perception of Material from Contact Sounds"](https://www.cs.ubc.ca/labs/lci/papers/docs2000/pai-KlaPai00.pdf). *Presence*. MIT Press. Retrieved December 19, 2026.
6. Menzies, Dylan (2007). ["Physical Audio for Virtual Environments, Phya in Review"](https://eprints.soton.ac.uk/371719/1/menzies2007b.pdf). *Proceedings of the 13th International Conference on Auditory Display*. Montreal. Retrieved December 19, 2026.
7. lostchocolatelab (April 14, 2010). ["Audio Implementation Greats #7: Physics Audio [Part 2]"](https://designingsound.org/2010/04/14/audio-implementation-greats-7-physics-audio-part-2/). *Designing Sound*. Retrieved December 19, 2026.
8. Lloyd, Brandon; Raghuvanshi, Nikunj. ["Sound Synthesis for Impact Sounds in Video Games"](https://www.microsoft.com/en-us/research/?p=186041). *Microsoft Research*. Retrieved December 19, 2026.
9. ["ContactListener Class Reference"](https://jrouwe.github.io/JoltPhysics/class_contact_listener.html). *Jolt Physics*. Retrieved December 19, 2026.
10. ["EstimateCollisionResponse.h File Reference"](https://jrouwe.github.io/JoltPhysics/_estimate_collision_response_8h.html). *Jolt Physics*. Retrieved December 19, 2026.
11. ["Collision.impulse"](https://docs.unity.com/en-us/engine/6000.7/script-reference/unityengine/collision/impulse). *Unity 6 Scripting Reference*. Unity Technologies. Retrieved December 19, 2026.
12. ["Using Jolt Physics"](https://docs.godotengine.org/en/4.6/tutorials/physics/using_jolt_physics.html). *Godot Engine documentation*. Retrieved December 19, 2026.
13. Soraghan, Sean. ["Impacter and Unreal: Controlling the Impacter Plug-in Using Game Physics"](https://audiokinetic.com/impacter-and-unreal-controlling-the-impacter-plug-in-using-game-physics). *Audiokinetic*. Retrieved December 19, 2026.
14. lostchocolatelab (April 1, 2010). ["Audio Implementation Greats #6: Physics Audio [Part 1]"](https://designingsound.org/2010/04/01/audio-implementation-greats-6-physics-audio-part-1/). *Designing Sound*. Retrieved December 19, 2026.
15. ["PhysicsMaterial Class Reference"](https://jrouwe.github.io/JoltPhysics/class_physics_material.html). *Jolt Physics*. Retrieved December 19, 2026.
16. ["Physical Materials User Guide"](https://dev.epicgames.com/documentation/unreal-engine/physical-materials-user-guide-for-unreal-engine). *Unreal Engine 5.9 Documentation*. Epic Games. Retrieved December 19, 2026.
17. ["Creating Dynamic Scrape Sounds in Unity using ADX2"](https://blog.criware.com/index.php/2019/12/17/creating-dynamic-scrape-sounds-in-unity-using-adx2/). *CRI Middleware Blog*. December 17, 2019. Retrieved December 19, 2026.
18. ["Architecture of Jolt Physics"](https://jrouwe.github.io/JoltPhysics/). *Jolt Physics*. Retrieved December 19, 2026.
19. ["Sound Concurrency Reference Guide"](https://dev.epicgames.com/documentation/unreal-engine/sound-concurrency-reference-guide). *Unreal Engine 5.9 Documentation*. Epic Games. Retrieved December 19, 2026.
20. Jean, Mathieu. ["How to get a hold on your voices - Optimizing for CPU"](https://www.audiokinetic.com/en/how-to-get-a-hold-on-your-voices-optimizing-for-cpu-part-1). *Audiokinetic*. Retrieved December 19, 2026.
