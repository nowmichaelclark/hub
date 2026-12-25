# Save systems

---

**Save systems** store a player's progress so that a game can stop and later go on from the same place. A save system decides what to store and in which format, writes the file so that a crash cannot leave it empty, lets the format change between versions of the game, and may copy saves to the cloud so that a player can go on from another device. Engines and platforms give tools for each step, but the rules for keeping saves safe come from file systems and data formats in general.

**Contents**

- 1 What to save
- 2 Writing the file safely
- 3 Changing the format
- 4 Cloud saves
- 5 See also
- 6 References

## What to save

Godot's guide to saving games starts by putting every object that must be saved into a group called "Persist", and the save code then walks through every node in that group.[1] The guide compares two formats. JSON is easy to read and debug, but its text files are much larger than binary ones, and it cannot hold some engine types, such as Vector2, Vector3, Color, Rect2 and Quaternion, without code to convert them.[1] Godot's own binary serialization, through the FileAccess functions store_var and get_var, gives smaller files and handles most common types.[1] For the player's settings, the guide points to a separate class, ConfigFile.[1]

Valve's Steam Cloud guide gives advice on the size and shape of saves that holds for any game. It asks developers to keep save files small, to split saves by how often each part changes so that unchanged data is not uploaded again, and to keep settings that belong to one machine, such as video settings, out of the saves.[2]

## Writing the file safely

A save must survive the game or the device stopping in the middle of a write. Many programs update a file by writing a new copy and then renaming it over the old one. Jonathan Corbet of LWN described in 2009 how the ext4 file system on Linux could still lose such files: ext4 delays the moment that it writes new data to the disk, so after a crash some users found that every file written during the previous session had become empty.[3] He described patches that make ext4 write the data first when one file is renamed over another, but he wrote that programs that need their data to last should call fsync() or fdatasync(), which force the data to the disk and cost time.[3]

## Changing the format

A game that is updated must still read the saves of older versions. The best practices of Protocol Buffers, Google's binary data format, give rules that apply to any versioned format. Never reuse the number of a field for something new, because old data may still use it; reserve the numbers of deleted fields; and almost never change the type of a field, because old data will then be read wrongly.[4] The same page advises against required fields, because a field that is needed today may have no sensible value in a later version.[4]

## Cloud saves

Steam offers two ways to store saves in the cloud. The Steam Cloud API needs code in the game and gives finer control, while Steam Auto-Cloud needs no code: the developer names the folders and file patterns, and Steam syncs them when the game starts and exits.[2] The developer sets a quota of bytes and files for each user.[2]

On Android, Google Play Games Services stores a saved game as a binary blob of at most 3 MB that the game itself reads and writes, together with metadata such as a name, a description, the playing time and a cover image.[5] A game can read and write saves while the device is offline, and the service syncs them when the connection returns.[5] Conflicts happen when a player runs the game on two devices and one of them cannot reach the service; Google advises loading the latest save when the game starts or resumes and saving often.[5] When a player links a guest account to an account that already has progress, Google advises showing both before one replaces the other.[5]

## See also

- [[Time and offline progress|Background/Time and offline progress]]
- [[Deterministic replays|Background/Deterministic replays]]
- [[Seeded randomness|Background/Seeded randomness]]
- [[Android changes for game developers|Background/Android changes for game developers]]
- [[Failure and respawning in games|Background/Failure and respawning in games]]

## References

1. ["Saving games"](https://docs.godotengine.org/uk/4.4/_sources/tutorials/io/saving_games.rst.txt) (Godot 4.4). *Godot Engine documentation*. Retrieved December 18, 2026.
2. ["Steam Cloud"](https://partner.steamgames.com/doc/features/cloud). *Steamworks Documentation*. Valve. Retrieved December 18, 2026.
3. Corbet, Jonathan (March 11, 2009). ["ext4 and data loss"](https://lwn.net/Articles/322823/). *LWN.net*. Retrieved December 18, 2026.
4. ["Proto Best Practices"](https://protobuf.dev/best-practices/dos-donts/). *Protocol Buffers Documentation*. Retrieved December 18, 2026.
5. ["Cloud save"](https://developer.android.com/games/pgs/savedgames). *Android Developers*. Retrieved December 18, 2026.
