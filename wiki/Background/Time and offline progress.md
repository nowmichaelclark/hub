# Time and offline progress

---

**Time and offline progress** is the problem of measuring time in a game that a player closes, reopens and plays on a device whose clock they control. Programs have two kinds of clock: a wall clock that tells the date and can be changed, and a monotonic clock that only moves forward but means nothing across a restart. Local time adds time zones and daylight saving time, whose rules change over the years, so platforms count Unix time in Coordinated Universal Time and keep the local rules in databases that receive updates. Games that change while they are closed, such as Animal Crossing and idle games, must work out what happened in the time between, and decide what to do when a player moves the clock to cheat.

**Contents**

- 1 Wall-clock and monotonic time
- 2 Time zones and daylight saving time
- 3 Players who change the clock
- 4 Simulating time away
- 5 See also
- 6 References

## Wall-clock and monotonic time

Python's documentation shows the difference. time.time() reads the system clock, and although it normally goes up, "it can return a lower value than a previous call if the system clock has been set back".[1] time.monotonic() reads "a clock that cannot go backwards" and that system clock updates do not affect, but its starting point is undefined, so only the difference between two readings means anything.[1] So a monotonic clock measures how long something took inside one run of a program, and the wall clock is the only one that can tell how long the program was closed.[1]

Browsers have the same pair. MDN says that Date.now() follows the system clock and can be changed by clock adjustments, while performance.now() is measured from a monotonic clock that never goes back.[2] The specification asks that performance.now() keeps counting while the device sleeps, but MDN reports that it appears only browsers on Windows keep counting through sleep, and it lists open bugs for other browsers.[2] The Godot engine's Time class makes the same split. It warns that its methods that read the system time use a clock that the user can set by hand, and for exact timing it points to its tick counters, which never decrease.[3]

## Time zones and daylight saving time

A wall clock can give local time or Coordinated Universal Time (UTC). Godot's Time class can return the date and time in either form, but `get_unix_time_from_system()`, which the operating system implements, always gives UTC, as a count of the seconds since the start of January 1, 1970.[3] Its date dictionary has a flag for daylight saving time (DST), while its conversion methods treat all values as if they were in one zone and do not convert between zones or apply DST.[3] The current zone comes back as a name and a bias, the offset from UTC in minutes, since some zones are not a whole number of hours from UTC.[3]

The rules of local time change. The Time Zone Database that the Internet Assigned Numbers Authority (IANA) maintains holds the history of local time for many places around the world, and it records the changes that political bodies make to zone borders, offsets from UTC and DST rules.[4] It is updated from time to time, and as of December 2026 the latest was 2026f, released on October 27, 2026.[4] Since Android 10, Android has updated its DST and time zone rules through a separate module, and its documentation says that this data can change often for religious, political and geopolitical reasons.[5] Apple's `TimeZone` type gives the offset from GMT and the DST offset for any date, the date of the next DST change and the version of the zone data. Its `autoupdatingCurrent` value follows changes that the user makes to the zone, and Apple notes that database entries such as "America/Los_Angeles" are identifiers, not display names.[6]

## Players who change the clock

Animal Crossing: New Horizons follows the console's clock, so players "time travel" by turning off the Switch's internet time and setting the date by hand.[7] The game reacts to a large jump as it would to a real absence: weeds grow and lower the island's rating, residents who feel ignored may leave, and turnips spoil if the player goes back in time or forward past the next Sunday.[7] In a November 2020 update, Nintendo limited jumps forward so that players could no longer reach future seasonal events early, while travel back in time still works.[8]

## Simulating time away

Idle games keep earning while they are closed. The Clicker Heroes blog describes how that game does it: when the player leaves, it records the damage per second that the player's heroes deal without clicking, and when the player returns it runs an offline simulation with only that damage.[9] Gold builds up until the heroes can no longer beat the enemies, active skills and clicks add nothing, and the game spends no gold for the player.[9] The blog says there is no fixed time limit on this offline progress.[9]

## See also

- [[Save systems|Background/Save systems]]
- [[Frame pacing and hitches on PC|Background/Frame pacing and hitches on PC]]
- [[Seeded randomness|Background/Seeded randomness]]

## References

1. ["time — Time access and conversions"](https://docs.python.org/3/library/time.html). *Python documentation*. Retrieved December 18, 2026.
2. ["Performance: now() method"](https://developer.mozilla.org/en-US/docs/Web/API/Performance/now). *MDN Web Docs*. Retrieved December 18, 2026.
3. ["Time"](https://docs.godotengine.org/en/stable/classes/class_time.html). *Godot Engine documentation*. Read from its source in the godot repository. Retrieved December 19, 2026.
4. ["Time Zone Database"](https://www.iana.org/time-zones). *Internet Assigned Numbers Authority*. Retrieved December 19, 2026.
5. ["Time Zone Data module"](https://source.android.com/docs/core/ota/modular-system/timezone). *Android Open Source Project*. Retrieved December 19, 2026.
6. ["TimeZone"](https://developer.apple.com/documentation/foundation/timezone). *Apple Developer Documentation*. Retrieved December 19, 2026.
7. Voigt, Austin (April 20, 2020; updated February 10, 2026). ["Animal Crossing: New Horizons: How To Time Travel - What Happens When You Time Travel?"](https://www.nintendolife.com/guides/animal-crossing-new-horizons-how-to-time-travel-what-happens-when-you-time-travel). *Nintendo Life*. Retrieved December 18, 2026.
8. Ruppert, Liana (November 20, 2020). ["Winter Animal Crossing: New Horizons Update Changes Time Travel"](https://www.gameinformer.com/2020/11/20/winter-animal-crossing-new-horizons-update-changes-time-travel). *Game Informer*. Retrieved December 18, 2026.
9. Binh (July 6, 2025). ["Offline Progression in Clicker Heroes: How Idle Games Track Your Progress"](https://blog.clickerheroes.com/?p=1902). *Clicker Heroes Blog*. Retrieved December 18, 2026.
