# Pathfinding and steering

---

**Pathfinding** is the part of game artificial intelligence that finds a route for a character from one place to another, and **steering** is the part that moves the character along that route while it avoids obstacles and other characters. In games the two usually work in layers: a search such as the A* algorithm plans a route over a simplified map of the walkable space, and local rules then turn the route into smooth movement.

A* was published in 1968 and is still the usual search. Navigation meshes describe walkable space as polygons, and flow fields let hundreds or thousands of units share one set of directions instead of searching one path each. Craig Reynolds' boids of 1987 showed that flocks emerge when each member follows a few local rules, and they are the base of many steering methods.

**Contents**

- 1 Search
  - 1.1 The A* algorithm
  - 1.2 Navigation meshes
- 2 Flow fields
- 3 Steering and flocking
- 4 See also
- 5 References

## Search

### The A* algorithm

Peter Hart, Nils Nilsson and Bertram Raphael of the Stanford Research Institute published A* in July 1968, in IEEE Transactions on Systems Science and Cybernetics. They noted that no theory had guided the design of efficient search methods for least-cost paths through graphs, and showed how knowledge about a problem could be built into a formal theory of search.[1] A* ranks each candidate node by the sum `f(n) = g(n) + h(n)`, where `g(n)` is the cheapest cost found so far from the start to node `n` and `h(n)` is an estimate of the remaining cost to the goal.[1] If the estimate never exceeds the true remaining cost, A* is certain to find a cheapest path; under a further consistency condition, it expands no more nodes than any other algorithm that guarantees such a path with the same information.[1]

### Navigation meshes

A navigation mesh, or navmesh, represents the space that a character can walk on as a set of polygons, and the search then runs over the polygons instead of over a fine grid. Daniel Brewer describes navmeshes in the book Game AI Pro as a widely used and efficient way to represent navigable space, and says that an ideal one is made of large, convex polygons.[2] Each polygon can also store information for the search, such as the nearby cover, so that A* can prefer a safe route over the shortest one by raising the cost of exposed path segments.[2]

## Flow fields

When many units move to the same goal, searching a separate path for each one is costly, and paths that cross lead to units that block each other. Elijah Emerson described this problem in the strategy game Supreme Commander 2, where units followed fixed A* paths and stopped and waited when they collided, and rerouting them in large battles made the collisions worse.[3]

His replacement split the map into sectors of 10 by 10 grid squares, each square 1 meter (3.3 ft) wide, joined by portals at the sector edges. A fast A* search over the portal graph chooses the sectors, and each sector then gets three grids: a cost field that marks walls and the cost of crossing each square, an integration field that spreads outward from the goal like a wave and stores the total cost to reach it, and a flow field that stores a direction for each square.[3] A unit looks up the direction of the square it stands on, or steers straight to the goal when a line-of-sight flag says that the way is clear. Flow fields are cached and shared, so units with different goals can reuse them.[3] Emerson describes the technique as moving hundreds to thousands of agents.[3]

## Steering and flocking

Craig Reynolds presented boids at SIGGRAPH 1987, in a paper on flocks, herds and schools. Each simulated bird is an independent actor that sees only the flockmates near it.[4] Three behaviors, in falling order of priority, produce a flock: avoid collisions with nearby flockmates, match their velocity, and stay close to the center of the nearby group.[4] Reynolds did not average the behaviors, because opposite urges can cancel out. He gave the most important one the first share of a fixed budget of acceleration.[4]

Reynolds found that boids that could see the whole flock gathered unrealistically, so the local view is part of the method.[4] For obstacles he preferred steering toward the edge of an obstacle's outline to a force field that pushes boids away, because a force field fails when a boid heads straight at the obstacle.[4] The simple version compares every boid with every other, so its cost grows with the square of the flock size, and in his test 80 boids took about 95 seconds for each frame on the hardware of the time.[4]

## See also

- [[Procedural animation|Background/Procedural animation]]
- [[Seeded randomness|Background/Seeded randomness]]
- [[Traversal in games|Background/Traversal in games]]
- [[Paths and trails on terrain|Background/Paths and trails on terrain]]

## References

1. Hart, P. E.; Nilsson, N. J.; Raphael, B. (1968). ["A Formal Basis for the Heuristic Determination of Minimum Cost Paths"](https://ieeexplore.ieee.org/document/4082128). *IEEE Transactions on Systems Science and Cybernetics*. 4 (2): 100–107.
2. Brewer, Daniel. ["Tactical Pathfinding on a NavMesh"](http://www.gameaipro.com/GameAIPro/GameAIPro_Chapter27_Tactical_Pathfinding_on_a_NavMesh.pdf). In *Game AI Pro*. Retrieved December 13, 2026.
3. Emerson, Elijah. ["Crowd Pathfinding and Steering Using Flow Field Tiles"](http://www.gameaipro.com/GameAIPro/GameAIPro_Chapter23_Crowd_Pathfinding_and_Steering_Using_Flow_Field_Tiles.pdf). In *Game AI Pro*. Retrieved December 13, 2026.
4. Reynolds, Craig W. (1987). ["Flocks, Herds, and Schools: A Distributed Behavioral Model"](https://doi.org/10.1145/37402.37406). *Computer Graphics (SIGGRAPH '87)*. 21 (4): 25–34.
