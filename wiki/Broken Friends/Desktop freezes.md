# Desktop freezes

**Desktop freezes** are the long stops of about 0.9 s (and some of 5 s) that Mikey's playtest laptop showed in the S-125 playtest. The S-136 and S-140 sessions traced them to the desktop compositor, not to the game. As of 2026-11-15 the kernel call behind them is not known.

## The test laptop

Fedora 45, KDE Plasma 6.8.2 on Wayland. The laptop is a hybrid: an Intel UHD GPU drives the screen and draws the desktop, and an NVIDIA GTX 1650 (driver 615.78) draws the game. Each frame the game hands to the desktop is a present call. KWin, the KDE compositor, is the program that puts all windows on the screen.

## What was found

In a long frame, the game waits in the present call of the NVIDIA driver (`ioctl` in `drmSyncobjTimelineWait`) until the desktop takes the frame. A script looked at the game's main thread 50 times a second and ran `gdb` for its stack when the thread stood still for 250 ms. Every stack was the same.

The same script then watched KWin's main thread. During a game freeze of 946 ms, KWin was on the CPU for 936 ms without a pause, all of it in one kernel call. With no game running, KWin stopped for 932 ms and for 944 ms in two tests of a few minutes. The system log had "The main thread was hanging temporarily!" from KWin at the same seconds as the long frames of the first minute.

One label was wrong. "Script time, process" of 15.6 ms was not script time. It is Godot's `TIME_PROCESS` monitor: the slowest process step of each second, including draw and present. The real script time was about 0.5 ms a frame, and physics about 0.8 ms.

## Settings that were tested

Each run lasted 8 minutes with the bear standing still. The counts are small and KWin's stalls vary from run to run, so they are not a ranking.

| Setting | Freezes of about 0.9 s |
|---|---|
| Default (X11 through XWayland, vsync on) | 3 |
| Native Wayland (`--display-driver wayland`) | 9 |
| Vsync off, 144 fps limit | 1 |
| Mailbox vsync, 144 fps limit | 0 |
| Intel GPU (`--gpu-index 0`, 4 minutes) | 0, but 12 fps |

With mailbox vsync the game does not wait for the desktop, so the recorder sees no long frame. The picture on the screen still stops when KWin stops. The game keeps its default vsync for that reason.

## Not known yet

S-140 ran a stack trace of KWin several times on 2026-11-15. Each run of 8 minutes caught no stall, and the last "hanging" line in the log was from 2026-11-14 at 23:11. If the freezes return, the trace must run while the game plays. Suspects, none checked [unverified]: a probe of the monitor ports of the NVIDIA GPU, memory compaction (the laptop has 7.6 GB of RAM and uses swap, and the kernel log has NVIDIA "Out of memory" lines), and the game controller plugin of KWin. PowerDevil's monitor probe is cleared: `ddcutil detect` takes 0.2 s and causes no freeze.

## What changed in the game

The playtest recorder now splits each frame into parts (draw and present, idle, physics, script, other). Each hitch event carries them, and the report counts hitches outside the game code, so a playtest shows at once whether a freeze is in the game. The report names the two Godot monitors correctly, and `session.json` records the display server and the session type.

The same tests found a separate problem, a GPU time of 80 ms on the Intel GPU, which [[Integrated GPU speed|Broken Friends/Integrated GPU speed]] covers. Freezes that do come from the game, such as a change of zone, are on [[Faults in the running game|Broken Friends/Faults in the running game]].

## Related pages

- [[Frame pacing and hitches on PC|Background/Frame pacing and hitches on PC]]
- [[Loading worlds in the background|Background/Loading worlds in the background]]
- [[Playtest recorder and autoplay|Broken Friends/Playtest recorder and autoplay]]
