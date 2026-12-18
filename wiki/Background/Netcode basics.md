# Netcode basics

---

**Netcode basics** are the main ways that a multiplayer game keeps the same game on several machines over a slow network. In lockstep, every machine runs the same simulation from the same commands. In a client-server game, one server runs the real simulation and each player's machine predicts what the server will say. In rollback, a game guesses the other player's input, shows the result at once, and replays the last few frames when the guess was wrong.

**Contents**

- 1 Lockstep: send commands, not units
- 2 Client and server: prediction and lag compensation
- 3 Rollback: guess, then correct
- 4 What each method needs
- 5 See also
- 6 References

## Lockstep: send commands, not units

The team that made the network code for *Age of Empires* found that sending the state of each unit (its position, status, action, facing and damage) on each update would limit the game to about 250 moving units.[1] They chose to run the same simulation on every machine and to give each machine the same set of player commands, timed so that every machine ran them at the same point.[1] The minimum target was a Pentium 90 with 16 MB of memory and a 28.8 modem, at a steady 15 frames per second.[1]

Turns were usually 200 milliseconds long, and a command issued in turn 1000 was run in turn 1002, so that the message had time to arrive while the game went on.[1] The game changed the turn length while it ran to keep play smooth as the network and the machines slowed or sped up.[1] For this strategy game, the team found that a delay of up to 250 milliseconds went unnoticed, 250 to 500 milliseconds was very playable, and more than 500 milliseconds started to be noticeable; a steady delay was better than one that changed, which felt jerky.[1]

A machine whose simulation ran differently was marked as out of sync, and the game stopped.[1] Finding the cause was hard, because small differences grew over time.[1]

## Client and server: prediction and lag compensation

In the design that Valve described for *Half-Life*, the server runs the real simulation, and the clients send it their commands.[2] To hide the delay, the client predicts its own player: it starts from the last state that the server confirmed and runs again every command that the server has not yet confirmed.[2] Sounds and other effects play only the first time that a command is predicted, not on each rerun.[2] When the server's answer differs, the client moves its player to the server's state.[2]

Other players are drawn slightly in the past, by interpolation.[2] For shots, the server uses lag compensation: it moves the other players back to where they were when the shooter fired, checks the hit, and then puts them back.[2] Projectiles are not compensated this way.[2] The cost is that a player can be hit after they have moved behind a corner on their own screen; Valve judged this acceptable for *Half-Life*, *Team Fortress* and *Counter-Strike*.[2]

## Rollback: guess, then correct

The usual way to play a fighting game online was to delay every player's input by the time that a packet takes to cross the network.[3] GGPO, which Tony Cannon described in *Game Developer* magazine in 2012, instead gives the local player's input to the game at once and guesses what the remote player will do from what they did before.[3] When the real input arrives and differs from the guess, GGPO goes back to the first wrong frame, guesses again from the new inputs, and runs the game forward to the current frame.[3] The aim is that the local player's character answers as fast as it does offline.[3]

The GGPO library describes rollback networking as the use of input prediction and speculative execution to send player inputs to the game immediately.[4] It is released under the MIT License, it is built for Windows, and it comes with a sample game called Vector War.[4]

## What each method needs

Lockstep relies on a simulation in which the same commands always give the same result, and the *Age of Empires* team had to stop the game when that failed.[1] The GGPO article says the same of the older delay method: if only the inputs decide the simulation, the same inputs give the same game on each machine.[3] Lockstep sends only commands, so it keeps the network traffic small when there are many units.[1] Rollback also needs the game to go back to an earlier frame and run forward again to the current one.[3] A client-server game sends state from the server instead, so the server's answer always wins and a client that predicted wrong is moved to match it.[2]

## See also

- [[Deterministic replays|Background/Deterministic replays]]
- [[Browser networking|Background/Browser networking]]
- [[Time and offline progress|Background/Time and offline progress]]
- [[Fairness in physics games|Background/Fairness in physics games]]

## References

1. Bettner, Paul (March 22, 2001). ["1500 Archers on a 28.8: Network Programming in Age of Empires and Beyond"](https://www.gamedeveloper.com/programming/1500-archers-on-a-28-8-network-programming-in-age-of-empires-and-beyond). *Game Developer*. Retrieved December 18, 2026.
2. Bernier, Yahn W. (2001). ["Latency Compensating Methods in Client/Server In-game Protocol Design and Optimization"](https://developer.valvesoftware.com/wiki/Latency_Compensating_Methods_in_Client/Server_In-game_Protocol_Design_and_Optimization). *Valve Developer Community*. Retrieved December 18, 2026.
3. Miller, Patrick (September 12, 2012). ["The lag-fighting techniques behind GGPO's netcode"](https://www.gamedeveloper.com/programming/the-lag-fighting-techniques-behind-ggpo-s-netcode). *Game Developer*. Retrieved December 18, 2026.
4. ["pond3r/ggpo"](https://github.com/pond3r/ggpo). *GitHub*. Retrieved December 18, 2026.
