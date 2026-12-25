# godot-rust in depth

---

**godot-rust in depth** covers how the godot-rust library, also called gdext, lets Rust code define classes for the Godot 4 engine and work with Godot's objects. A Rust struct becomes a Godot class by deriving a trait and naming a base class, and its fields become properties that GDScript and the editor can see. Every Godot object is reached through a smart pointer, `Gd<T>`, which tracks reference counts, checks borrows of Rust data at run time and turns access to a destroyed object into a panic rather than a crash.

Godot itself sets the rules for threads: its scene tree is not thread-safe, so work done on other threads must hand its results to the main thread. The library's own thread support is still experimental. Many mistakes, such as a failed cast or a broken borrow rule, cause a Rust panic, and on the web a panic aborts the whole game. Since Godot 4.2, a recompiled library can be reloaded without restarting the editor.

**Contents**

- 1 Classes
- 2 Properties
- 3 Gd and ownership
  - 3.1 Construction and destruction
  - 3.2 Borrowing Rust data
- 4 Calling the engine
- 5 Threads
- 6 Panics
- 7 Hot reloading
- 8 See also
- 9 References

## Classes

In godot-rust, a Godot class is a Rust struct that derives the `GodotClass` trait. Without further settings, its base class is `RefCounted`, as in GDScript when a script leaves out `extends`. The godot-rust book recommends `RefCounted` for bundles of data and `Resource` for data saved to disk, and a node type such as `Node3D` for a class that belongs in the scene tree. Since Rust has no inheritance, a class holds its Godot base object in a field of type `Base<T>`, through which its methods reach the base class's interface with `self.base()` and `self.base_mut()`.[1]

The book calls the use of `Object` itself, the root of the class tree, rare: it needs manual memory management and is harder to handle. Nodes are managed by hand too, so each one must either join the scene tree or be freed.[2]

## Properties

The `#[var]` attribute on a field registers it as a property that GDScript can read and write, like GDScript's `var` keyword, while `#[export]` also shows it in the editor's inspector, like GDScript's `@export`. An exported field is always also a variable. Rust enums without data in their variants can be exported as drop-down menus, stored either as integers or as strings. The book points out the trade-off for saved scenes: with integers, variants can be renamed but new ones may only be added at the end, while with strings, variants can be reordered or removed but not renamed.[3]

## Gd and ownership

The book calls `Gd<T>` the most powerful and versatile type in the library. It holds references to all Godot objects, whether engine types or Rust classes, tracks the memory of reference-counted types, gives safe access to Rust objects through interior mutability, detects destroyed objects and converts values between the Rust and engine representations.[2]

### Construction and destruction

A reference-counted class is created with `new_gd()` and destroyed automatically when its last reference goes away, including references held by the engine, for example by GDScript code. A manually managed class is created with `new_alloc()` and must be destroyed with `free()` or by an engine method such as `queue_free()`. A cast down the class tree with `cast()` panics if it fails, and `try_cast()` returns an error instead. The book warns that using destroyed objects is a common source of bugs in Godot and can cause undefined behavior, but that `Gd<T>` turns such access into a panic.[2]

### Borrowing Rust data

To use a Rust class's own fields and methods through a `Gd<T>`, code calls `bind()` for shared access or `bind_mut()` for exclusive access. These return guard objects, and the library checks Rust's borrow rules at run time and panics if they are broken. The book advises keeping guards in a narrow scope so that they do not block other access. A common mistake is to take a new pointer to the current object with `to_gd()` inside one of its own methods and call `bind_mut()` on it, which gives an immediate double-borrow panic.[4] The crate's documentation describes several levels for these checks: full diagnostics in development builds, panics on borrow errors in release builds by default, and an optional level with no checks, where mutable aliasing and access to a dead object are undefined behavior.[5]

## Calling the engine

Godot's classes are reached through the `godot::classes` module, and their methods are called directly on a `Gd<T>` pointer. Whether a method needs shared or exclusive access follows the engine's declaration of it, but the book notes that this is informational only and has no effect on safety. Rust has no default parameters, so for an engine function with optional arguments, the library adds a builder method with the suffix `_ex`. It takes the required arguments, offers a method for each optional one in any order, and ends with `done()`. For functions that the Rust interface does not know, such as those in a GDScript file, `call()` panics if the call fails, while `try_call()` returns an error.[6]

## Threads

Godot's documentation states that interacting with the active scene tree is not thread-safe. A thread can add a node to the tree only through a deferred call that runs on the main thread. It can, however, build a branch of nodes outside the active tree and hand it to the main thread to add, though several threads loading data this way risk changing shared resources at once. Godot's global singletons are thread-safe, and its rendering and physics servers can be used from threads when threaded operation is turned on in the project settings. Arrays and dictionaries can have their elements read and written from several threads, but an operation that changes their size needs a lock.[7]

On the Rust side, godot-rust's support for threads sits behind the `experimental-threads` feature, which adds synchronization to `Gd<T>` access and turns off checks that assume one thread. Its documentation warns of a high risk of unsoundness for now.[5]

## Panics

A Rust panic inside an extension shows up in several ways. Failed casts, failed dynamic calls, double borrows and access to destroyed objects all panic, as described above.[2][4][6] On the web, the book says, godot-rust cannot yet catch panics because of limits in the Rust compiler, so a panic aborts the whole game. It lists common causes in web builds: starting a thread in a build without thread support, using methods that panic, such as `Array::at` instead of `Array::get`, and calling `unwrap()` on an empty value.[8]

## Hot reloading

Before Godot 4.2, a GDExtension library could not be rebuilt while the editor was open. Since Godot 4.2, a recompiled Rust library is picked up without restarting the editor, and new classes appear as soon as the code is compiled.[9][1] The book notes that Godot 4.1 lacks the features that hot reloading needs.[10]

## See also

- [[Rust inside Godot|Background/Rust inside Godot]]
- [[Building a Rust GDExtension in CI|Background/Building a Rust GDExtension in CI]]
- [[Threads on phones|Background/Threads on phones]]
- [[Memory allocation for games|Background/Memory allocation for games]]
- [[Rust compile times|Background/Rust compile times]]
- [[Unloading native libraries|Background/Unloading native libraries]]
- [[Native crashes|Background/Native crashes]]

## References

1. ["Registering classes"](https://godot-rust.github.io/book/register/classes.html). *The godot-rust book*. Retrieved December 15, 2026.
2. ["Objects"](https://godot-rust.github.io/book/godot-api/objects.html). *The godot-rust book*. Retrieved December 15, 2026.
3. ["Registering properties"](https://godot-rust.github.io/book/register/properties.html). *The godot-rust book*. Retrieved December 15, 2026.
4. ["Registering functions"](https://godot-rust.github.io/book/register/functions.html). *The godot-rust book*. Retrieved December 15, 2026.
5. ["Crate godot"](https://docs.rs/godot/latest/godot/). *godot* (0.5.6). Docs.rs. Retrieved December 15, 2026.
6. ["Calling functions"](https://godot-rust.github.io/book/godot-api/functions.html). *The godot-rust book*. Retrieved December 15, 2026.
7. ["Thread-safe APIs"](https://docs.godotengine.org/en/4.4/tutorials/performance/thread_safe_apis.html). *Godot Engine documentation* (4.4). Retrieved December 15, 2026.
8. ["Export to Web"](https://godot-rust.github.io/book/toolchain/export-web.html). *The godot-rust book*. Retrieved December 15, 2026.
9. ["Hello World"](https://godot-rust.github.io/book/intro/hello-world.html). *The godot-rust book*. Retrieved December 15, 2026.
10. ["Compatibility and stability"](https://godot-rust.github.io/book/toolchain/compatibility.html). *The godot-rust book*. Retrieved December 15, 2026.
