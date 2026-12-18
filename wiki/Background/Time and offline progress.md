# Time and offline progress

---

**Time and offline progress** is the problem of measuring time in a game that a player closes, reopens and plays on a device whose clock they control. Programs have two kinds of clock: a wall clock that tells the date and can be changed, and a monotonic clock that only moves forward but means nothing across a restart. Games that change while they are closed, such as Animal Crossing and idle games, must work out what happened in the time between, and decide what to do when a player moves the clock to cheat.

**Contents**

- 1 Wall-clock and monotonic time
- 2 Players who change the clock
- 3 Simulating time away
- 4 See also
- 5 References

## Wall-clock and monotonic time

Python's documentation shows the difference. time.time() reads the system clock, and although it normally goes up, "it can return a lower value than a previous call if the system clock has been set back".[1] time.monotonic() reads "a clock that cannot go backwards" and that system clock updates do not affect, but its starting point is undefined, so only the difference between two readings means anything.[1] So a monotonic clock measures how long something took inside one run of a program, and the wall clock is the only one that can tell how long the program was closed.[1]

Browsers have the same pair. MDN says that Date.now() follows the system clock and can be changed by clock adjustments, while performance.now() is measured from a monotonic clock that never goes back.[2] The specification asks that performance.now() keeps counting while the device sleeps, but MDN reports that only browsers on Windows do this, so on other systems a measurement across a sleep comes out too short.[2]

## Players who change the clock

Animal Crossing: New Horizons follows the console's clock, so players "time travel" by turning off the Switch's internet time and setting the date by hand.[3] The game reacts to a large jump as it would to a real absence: weeds grow and lower the island's rating, residents who feel ignored may leave, and turnips spoil if the player goes back in time or forward past the next Sunday.[3] In a November 2020 update, Nintendo limited jumps forward so that players could no longer reach future seasonal events early, while travel back in time still works.[4]

## Simulating time away

Idle games keep earning while they are closed. The Clicker Heroes blog describes how that game does it: when the player leaves, it records the damage per second that the player's heroes deal without clicking, and when the player returns it runs an offline simulation with only that damage.[5] Gold builds up until the heroes can no longer beat the enemies, active skills and clicks add nothing, and the game spends no gold for the player.[5] The blog says there is no fixed time limit on this offline progress.[5]

## See also

- [[Save systems|Background/Save systems]]
- [[Frame pacing and hitches on PC|Background/Frame pacing and hitches on PC]]
- [[Seeded randomness|Background/Seeded randomness]]

## References

1. ["time — Time access and conversions"](https://docs.python.org/3/library/time.html). *Python documentation*. Retrieved December 18, 2026.
2. ["Performance: now() method"](https://developer.mozilla.org/en-US/docs/Web/API/Performance/now). *MDN Web Docs*. Retrieved December 18, 2026.
3. Voigt, Austin (April 20, 2020; updated February 10, 2026). ["Animal Crossing: New Horizons: How To Time Travel - What Happens When You Time Travel?"](https://www.nintendolife.com/guides/animal-crossing-new-horizons-how-to-time-travel-what-happens-when-you-time-travel). *Nintendo Life*. Retrieved December 18, 2026.
4. Ruppert, Liana (November 20, 2020). ["Winter Animal Crossing: New Horizons Update Changes Time Travel"](https://www.gameinformer.com/2020/11/20/winter-animal-crossing-new-horizons-update-changes-time-travel). *Game Informer*. Retrieved December 18, 2026.
5. Binh (July 6, 2025). ["Offline Progression in Clicker Heroes: How Idle Games Track Your Progress"](https://blog.clickerheroes.com/?p=1902). *Clicker Heroes Blog*. Retrieved December 18, 2026.
