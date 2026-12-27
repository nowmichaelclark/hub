# AI for many simple agents

---

In game development, **behavior selection** is the part of a character's artificial intelligence that decides what the character does next, such as patrol, flee or attack. The common methods are **finite state machines**, **behavior trees**, **utility systems** and **planners** such as goal-oriented action planning (GOAP). They differ in how easy they are to write and change, how predictable the results are, and how much work they need each frame, which matters when a game runs many simple characters at once.

Finite state machines are the oldest and simplest. Halo 2 was an early large user of behavior trees, The Sims chooses actions by scoring them, and F.E.A.R. used a planner with only three states in its state machine. Many games combine the methods.

**Contents**

- 1 Finite state machines
- 2 Behavior trees
- 3 Utility systems
- 4 Planners
- 5 Cost with many agents
- 6 See also
- 7 References

## Finite state machines

A finite state machine (FSM) gives a character a set of states, such as patrolling or chasing, and rules for moving from one state to another. In the book Game AI Pro, Michael Dawe and his co-authors describe FSMs as simple in concept, quick to code and easy to draw, which helps programmers talk with designers.[1] Their weakness is the transitions: as a machine grows, states may need links to nearly every other state, and reusing a behavior means copying states, which leads to an explosion of states.[1] A hierarchical state machine lets each state contain a state machine of its own, so that a shared behavior appears once.[1]

## Behavior trees

A behavior tree arranges behaviors in a hierarchy. Leaves are actions and conditions, and inner nodes combine them; each node reports success, failure or that it is still running.[2] A sequence node runs its children in order and stops at the first one that fails, which suits a fixed plan, and a selector tries its children in order until one succeeds, which gives fallback behavior.[2] Decorators wrap one child and change it, for example by repeating it.[2]

Damian Isla of Bungie described the AI of Halo 2 at the Game Developers Conference (GDC) in 2005. Its core was a hierarchy of about 50 behaviors arranged as a directed acyclic graph, in which one subtree can appear in several places.[3] The usual way of choosing was a prioritized list: the first child that could run did so, and a higher-priority sibling could take over on a later tick. Isla chose yes-or-no tests of relevance over numeric scores because they were easier to tune with many options.[3]

## Utility systems

A utility system scores every possible action and picks one of the best. In his chapter of Game AI Pro, David "Rez" Graham describes scores scaled to the range zero to one and shaped by response curves; The Sims uses a curve that lets a Sim ignore hunger until a threshold and then makes it urgent.[4] Picking the highest score is precise but can look robotic, and picking at random weighted by score adds variety but sometimes makes a poor choice.[4] Graham names curve design as subjective and says that designers spend much of their time tuning, and that an agent needs inertia, such as a bonus for its current action, to keep it from switching back and forth between actions with similar scores.[4]

## Planners

Goal-oriented action planning gives a character goals and a set of actions, each with conditions and effects, and lets a search find a chain of actions that reaches a goal. Jeff Orkin presented the AI of F.E.A.R. at GDC 2006 under the title "Three States and a Plan": its state machine had only three states, and the A* search handled both pathfinding and the planning of actions, so soldiers could plan again in real time when the situation changed.[5] Dawe and his co-authors write that GOAP lets designers make simple parts that combine into behaviors, but that it reduces the author's control, so characters may ignore a scripted scene.[1]

## Cost with many agents

The methods differ in cost. Dawe and his co-authors note that a behavior tree that is evaluated from the root every time generally takes longer to run than a state machine.[1] Isla reported that storing a whole behavior tree for each Halo 2 character would take about 192 kilobytes, while storing only the chain of active behaviors, about four levels deep, took about 25 kilobytes.[3] He also used tags, sets of bits, to switch off large parts of the tree for whole types of character, and added short-lived behaviors from event handlers instead of checking for rare events every frame.[3] Separating a tree's shared structure from each character's running state lets many characters use one tree, which saves memory in scenes with many characters.[2]

## See also

- [[Pathfinding and steering|Background/Pathfinding and steering]]
- [[Procedural animation|Background/Procedural animation]]
- [[Virtual pets|Background/Virtual pets]]
- [[Hysteresis|Background/Hysteresis]]
- [[Learned controllers for simulated characters|Background/Learned controllers for simulated characters]]

## References

1. Dawe, M.; Gargolinski, S.; Dicken, L.; et al. ["Behavior Selection Algorithms: An Overview"](http://www.gameaipro.com/GameAIPro/GameAIPro_Chapter04_Behavior_Selection_Algorithms.pdf). In *Game AI Pro*. Retrieved December 13, 2026.
2. Champandard, A.; Dunstan, P. ["The Behavior Tree Starter Kit"](http://www.gameaipro.com/GameAIPro/GameAIPro_Chapter06_The_Behavior_Tree_Starter_Kit.pdf). In *Game AI Pro*. Retrieved December 13, 2026.
3. Isla, Damian (March 11, 2005). ["GDC 2005 Proceeding: Handling Complexity in the Halo 2 AI"](https://www.gamedeveloper.com/programming/gdc-2005-proceeding-handling-complexity-in-the-i-halo-2-i-ai). *Game Developer*. Retrieved December 13, 2026.
4. Graham, David. ["An Introduction to Utility Theory"](http://www.gameaipro.com/GameAIPro/GameAIPro_Chapter09_An_Introduction_to_Utility_Theory.pdf). In *Game AI Pro*. Retrieved December 13, 2026.
5. ["Three States and a Plan: The AI of F.E.A.R."](https://gdcvault.com/play/1013394/Three-States-and-a-Plan). *GDC Vault*. 2006. Retrieved December 13, 2026.
