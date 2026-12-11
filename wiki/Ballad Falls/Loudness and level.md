# Loudness and level

**Loudness and level** is how Ballad Falls sets the volume of each loop, live and in an export. Since version 1.1 (2 December 2026) every loop plays at one [[loudness|Background/Loudness perception]], so a listener sets the volume once and presses next. A meter in the core measures each loop, and one fixed gain per loop, the trim, brings it to the target. A true-peak limiter at the end of the master chain stops the loudest peaks. Exports are louder than live playback, at the level that streaming services play.

## Before 1.1

Up to 1.0, a loop's level came from its voices. Each voice was calibrated to its layer's median loudness, and each profile's level was solved so that its loops landed on the catalog's median ([[Measures and checks|Ballad Falls/Measures and checks]]). Mikey's rule was "dynamic but sensible" (recorded by 16 October 2026). Quiet loops are wanted, but the listener should not need the volume knob ([[The sound and the words|Ballad Falls/Why it was decided/The sound and the words]]). The last stage of the master was a ceiling: a compressor at -3 dB with a 20:1 ratio and 6 ms of lookahead (PR #44).

This left a wide spread between loops. The trim of item 124b made some loops much louder (`docs/DONE.md`, #46). Corpus 20261009 #2, tui-doask, rose by 12 dB at 1:30 into a 2-minute render, and #0, gluith-vuisk, by 4.4 dB at 0:30.

## The decision

On 30 November 2026 Mikey decided on one loudness standard (`docs/DECISIONS.md`, queue item 124). Every loop plays at one level, with a true peak of -1 dBTP at most. Each loop gets one fixed trim, "never a gain that rides the music", so the dynamics inside a loop stay as they are. The limiter may take 3 dB at most. Exports are 48 kHz and 24-bit, with WAV as a new choice. Mikey also decided that the loudness work needs no ear test: Claude checks it by measurement.

The plan (PR #43) first aimed at -14 LUFS for live playback and exports alike. Measurement changed the live target (next section). The work landed in four pull requests, all merged on 1 December 2026, and shipped as 1.1 the next day (#55):

| Item | Pull request | What it added |
| --- | --- | --- |
| 124a | #44 | A loudness meter and a true-peak limiter in the core |
| 124b | #46 | Every loop at one level, from a trim and a render ahead |
| 124c | #48 | Exports at -14 LUFS, 48 kHz, 24-bit, and WAV |
| 124d | #50 | The render ahead in the Android app |

## The meter and the limiter

The meter follows ITU-R BS.1770-4 (`core/src/blocks/meter.rs`). It filters each channel with K-weighting and gives the momentary (400 ms), short-term (3 s) and integrated loudness in LUFS. The integrated reading gates out the quiet blocks, first at -70 LUFS and then at 10 LU under their mean. The meter also reads the true peak, 4x oversampled. It runs on what leaves the limiter, before the listener's volume, so it reads a loop as an export would hold it (`Core::meter`). The tools' own meter, `tools/meter.mjs`, gives the same readings and the loudness range of EBU Tech 3342.

The limiter (`core/src/blocks/limiter.rs`) is the master's last stage that shapes the sound. It holds the true peak, the highest point of the wave between the samples, at -1.0 dBTP. Its detector reads each channel 4x oversampled and aims 0.1 dB under the ceiling, for crests that fall between its points. The gain falls at once when a peak comes and climbs back with a time constant of 0.1 s. It is then averaged over the lookahead window, so it moves in straight lines with no step. The lookahead is the old ceiling's 6 ms, so the app's latency did not change. Below the ceiling the limiter passes the signal through unchanged, only delayed. The settings are in `data/loudness.txt`, under `[loudness limiter]`.

The listener's volume slider moved to after the limiter (#44).

## The live level

The trim (`core/src/trim.rs`) is one gain per loop, after the bus [[compressor|Background/Dynamics processing]] and before the limiter. It is the target less the loop's own level, and it does not follow the music.

The live target is -17.5 LUFS, not -14. On 1 December 2026 Mikey set it as the loudest level at which the limiter's checks hold (`docs/DECISIONS.md`). At -14 the limiter worked on the peaks of three loops in four. At -17, the median loop on Lite was limited most of the time. -17.5 held on 100 corpus loops at full quality and on 20 on Lite. At that level the limiter takes nothing for at least 95% of the time on the median loop.

The trim keeps each loop's true peak within the limiter's budget of 3 dB. The peakiest loops get a budget of 2 dB instead, and play under the target by the difference. With 3 dB the limiter worked most of the time on the three peakiest loops of 100, and their loudness range narrowed past the 0.5 LU check. With 2 dB they play about 1 dB lower, and the check holds.

A loop's opening keeps its build. A loop that opens quieter, with a late floor or a sparse start, is measured from where it is fully in (Mikey, 1 December 2026). So the trim does not lift its first seconds or make them quieter than before.

## The render ahead

A loop's level is not known until it is heard. So a second core renders the loop's first seconds ahead of time, with the trim off, and measures them (`js/level.js`, `dlrender --ahead`). It reads 20 seconds, or 60 seconds on Lite, whose level can fall over its first minute. Where a loop's late floor comes in within 60 seconds, it reads from there. The reading goes to the core that plays (`playMeasured`), which sets the trim from the loop's first step. On the web the second core runs in a Worker. It measures the loop that loads and the loop that comes next while this one plays.

Until a reading comes, the core estimates the level from the loop's notes (`core/src/generator/level.rs`). The estimate sums each layer's power, from its voices' loudness over a note's life, with a weight per layer. The weights were fitted by least squares on 329 corpus loops from seeds 1 to 6, never on the checks' corpus (`tools/trim-fit.py`, `[loudness estimate]`). If the measured level arrives after the loop has started, the trim glides to it once, at 0.5 dB a second at most, and then holds. So long pieces and Endless keep their arcs.

At first the Android app played on the notes' estimate alone: a WebAssembly render in a Worker beside the native core held the page up on the emulator (#46). Item 124d gave the native engine its own second core (`android/native/src/ahead.rs`) on a background thread. It renders half a second of audio, then rests five times as long as that took, so it uses a sixth of one core at most. Its readings match `dlrender --ahead` to three decimals on six corpus loops (#50). On CI's emulator it costs the audio thread 3% to 4% (#66).

Diagnostics in the app shows the loop's level (#48, #50).

## The export level

An export plays at -14 LUFS (Mikey, 1 December 2026: "Yes, -14 for exports"), about 3.5 dB louder than the same loop live. At -17.5, uploads played about 3.5 dB under other content on YouTube and Spotify (`docs/DECISIONS.md`). The CHANGELOG for 1.1 calls this "the level YouTube and Spotify play at".

An export is measured before it is written. The core plays the piece with no trim and under the limiter, for its first 30 minutes at most. Then it makes up to three 60-second passes for what the limiter takes off. It then writes the file with one exact trim (`TRIM_EXPORT`, #48).

When loudness and dynamics conflict in an export, dynamics win (Mikey, 1 December 2026). The export's limiter budget is 2 dB: the largest that keeps 95% of the checks' corpus of 100 loops within 0.5 LU of the loudness range they have live. With 2.5 dB, 7 loops were narrower, and with 3 dB, 11 (`data/loudness.txt`, `[loudness export]`). One budget serves every loop, because a search per loop would cost export time. So 52 of the 100 loops reach -14, and the punchiest land under it. The median export is -14.5 LUFS (#48).

FLAC and WAV exports are 48 kHz and 24-bit. Opus stays at 48 kHz. Diagnostics shows the last export's level.

## The checks

- `tools/loudness.mjs --check` measures corpus loops three ways: the core's meter, ffmpeg's `ebur128` filter and `tools/meter.mjs`. Their loudness readings must agree within 0.1 LU. The core's true peak must be within 0.1 dB of ffmpeg's, and every true peak must be at most -1.0 dBTP.
- `tools/trim.mjs --check` holds item 124b. Each loop must land within 1 LU of its own target (95% of loops) and within 2 LU (all). The limiter takes 3 dB at most, and on the median loop it acts in 5% of the blocks or fewer. The trim moves no faster than 0.5 dB a second. Against `main`, each loop's loudness range stays within 0.5 LU, and its first 10 seconds are at most 0.5 LU quieter against its level.
- `tools/export.mjs --level 10` holds the export's level, true peak and loudness range. It is CI's `level` job.
- `node tools/meter.mjs --selftest` checks the meter against reference signals with known answers.

## Ideas not built

As of December 2026, two ideas from item 124 wait in `docs/inbox.md`. One is stems for video makers, a file per layer. The other is an "unmastered" 24-bit export with no trim and no limiter, only if someone asks.

## Sources

- `data/loudness.txt`, `core/src/trim.rs`, `core/src/blocks/limiter.rs`, `js/level.js` and `tools/README.md` in the balladfalls repo, at `main` (e5f0c12, 11 December 2026).
- `docs/DECISIONS.md`: the lines of 30 November and 1 December 2026.
- `docs/DONE.md`: the lines for #44, #46, #48, #50 and #66.
- The commit messages of PRs #43, #44, #46, #48, #50 and #55.
- `CHANGELOG.md`, the 1.1 entry.

## Weak spots

- The header of `tools/trim.mjs` still says "every loop at -14 LUFS". The settings file, the decisions and the pull request say -17.5, and this page follows them.
- The figures for the export budget (52 of 100 loops at -14, the median -14.5) are from #48 as `docs/DONE.md` records them. They were not measured again for this page.
- The streaming services' own targets are on [[Loudness perception|Background/Loudness perception]]. This page does not check them again.

## See also

- [[The mix, reviewed|Ballad Falls/What the ears found/The mix, reviewed]]
- [[Measures and checks|Ballad Falls/Measures and checks]]
- [[Codes, exports and screens|Ballad Falls/Why it was decided/Codes, exports and screens]]
- [[Loudness perception|Background/Loudness perception]]
- [[Dynamics processing|Background/Dynamics processing]]
