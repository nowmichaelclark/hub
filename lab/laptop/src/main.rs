//! Times Broken Friends' generator on this computer with and without the lab's
//! patches, and compares its worlds with the worlds of the lab's computer.
//!
//! From the hub's folder, on Linux and on Windows:
//!
//!     cargo run --release --manifest-path lab/laptop/Cargo.toml
//!
//! It works in `lab/work/laptop` only, on two copies of the game that it makes
//! there. It needs git and Rust. Add the folder of the game or an address if
//! the game is not beside the hub's folder.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

const GAME: &str = "https://github.com/nowmichaelclark/brokenfriends";
const PATCHES: [&str; 6] = [
    "1-caves-in-a-band",
    "2-sixteen-at-once",
    "3-one-thread-steps",
    "4-same-bits",
    "5-near-shapes",
    "6-runnels",
];
/// Runs of each version, turn by turn, so that a computer that gets warm slows
/// both.
const ROUNDS: usize = 3;
/// For `lab-check`: runs, zones, cave worlds, one chunk of so many.
const ASK: [&str; 4] = ["1", "3", "3", "8"];

fn main() {
    if let Err(e) = work() {
        eprintln!("\nThe test stopped: {e}");
        std::process::exit(1);
    }
}

fn work() -> Result<(), String> {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lab = here.parent().ok_or("no lab folder")?;
    let hub = lab.parent().ok_or("no hub folder")?;
    let work = lab.join("work").join("laptop");
    std::fs::create_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;
    let base = read(&lab.join("patches/today/BASE"))?;
    let base = base.trim();

    let arg = std::env::args().nth(1);
    let beside = hub.parent().map(|p| p.join("brokenfriends"));
    let from = match (arg, beside) {
        (Some(a), _) if Path::new(&a).exists() => {
            let full = std::fs::canonicalize(&a).map_err(|e| e.to_string())?;
            // Windows writes a full path in a form that git does not read.
            full.display().to_string().trim_start_matches(r"\\?\").to_string()
        }
        (Some(a), _) => a,
        (None, Some(b)) if b.join(".git").exists() => b.display().to_string(),
        _ => GAME.to_string(),
    };

    let (old, new) = (work.join("before"), work.join("after"));
    for dir in [&old, &new] {
        copy_of_game(&from, base, dir)?;
    }
    for name in PATCHES {
        // A hub on Windows can have other line ends; the game's copy has not.
        let text = read(&lab.join(format!("patches/today/{name}.patch")))?.replace("\r\n", "\n");
        let file = work.join(format!("{name}.patch"));
        std::fs::write(&file, text).map_err(|e| e.to_string())?;
        let file = file.display().to_string();
        run(Command::new("git").current_dir(&new).args(["apply", "--whitespace=nowarn", &file]))?;
    }
    for dir in [&old, &new] {
        let to = dir.join("lab_check");
        std::fs::create_dir_all(to.join("src")).map_err(|e| e.to_string())?;
        for f in ["Cargo.toml", "src/main.rs"] {
            let from = here.join("check").join(f);
            std::fs::copy(&from, to.join(f)).map_err(|e| format!("{}: {e}", from.display()))?;
        }
        println!("Building {} ...", dir.display());
        run(Command::new("cargo").current_dir(&to).args(["build", "--release", "--quiet"]))?;
    }

    let mut results = [Lines::new(), Lines::new()];
    for round in 1..=ROUNDS {
        for (k, dir) in [&old, &new].into_iter().enumerate() {
            println!("Round {round} of {ROUNDS}, {} ...", ["before", "after"][k]);
            let exe = format!("lab_check/target/release/lab-check{}", std::env::consts::EXE_SUFFIX);
            let out = run(Command::new(dir.join(exe)).args(ASK))?;
            for line in out.lines() {
                add(&mut results[k], line);
            }
        }
    }
    let [before, after] = results;
    if std::env::args().any(|a| a == "--write-expected") {
        let text = |l: &Lines| -> String {
            l.iter().map(|(k, v)| format!("{k} {}\n", v.hashes.join(" "))).collect()
        };
        for (l, f) in [(&before, "before"), (&after, "after")] {
            std::fs::write(here.join(format!("worlds-{f}.txt")), text(l)).map_err(|e| e.to_string())?;
        }
    }
    report(here, &before, &after)
}

/// What the runs said of one thing: its times and its hashes.
#[derive(Default)]
struct Seen {
    ms: Vec<f64>,
    hashes: Vec<String>,
    /// Two runs on this computer gave different worlds.
    uneven: bool,
}
type Lines = BTreeMap<String, Seen>;

/// Reads a line such as `ground plain 1 ms 1230 heights 0123 all 4567`.
fn add(to: &mut Lines, line: &str) {
    let w: Vec<&str> = line.split_whitespace().collect();
    if w.len() < 5 || w[3] != "ms" {
        return;
    }
    let seen = to.entry(w[..3].join(" ")).or_default();
    seen.ms.extend(w[4].parse::<f64>());
    let hashes: Vec<String> = w[5..].iter().map(|v| v.to_string()).collect();
    seen.uneven |= !seen.hashes.is_empty() && seen.hashes != hashes;
    seen.hashes = hashes;
}

fn middle(mut t: Vec<f64>) -> f64 {
    t.sort_by(f64::total_cmp);
    t.get(t.len() / 2).copied().unwrap_or(f64::NAN)
}

fn report(here: &Path, before: &Lines, after: &Lines) -> Result<(), String> {
    let threads = std::thread::available_parallelism().map_or(0, |n| n.get());
    println!("\n--- copy from here ---");
    println!(
        "Lab result: {} {}, {threads} threads",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    for (what, name) in [
        ("ground plain", "ground, plain"),
        ("ground seeded", "ground, planet"),
        ("caves plain", "cave pieces, plain"),
        ("caves seeded", "cave pieces, planet"),
    ] {
        let sum = |l: &Lines| -> f64 {
            l.iter().filter(|(k, _)| k.starts_with(what)).map(|(_, v)| middle(v.ms.clone())).sum()
        };
        let (a, b) = (sum(before), sum(after));
        println!("{name}: {a:.0} to {b:.0} ms, {:.1} times as fast", a / b);
    }
    for (l, f) in [(before, "before"), (after, "after")] {
        let want = read(&here.join(format!("worlds-{f}.txt")))?;
        let want: Vec<&str> = want.lines().collect();
        let mut other = Vec::new();
        for (k, v) in l {
            let mine = format!("{k} {}", v.hashes.join(" "));
            if !want.contains(&mine.as_str()) {
                other.push(k.as_str());
            }
        }
        print!("same worlds as the lab, {f}: {} of {}", l.len() - other.len(), l.len());
        if !other.is_empty() {
            print!(" (not {})", other.join(", "));
        }
        println!();
        if l.values().any(|v| v.uneven) {
            println!("two runs {f} gave different worlds on this computer");
        }
    }
    println!("--- to here ---");
    Ok(())
}

fn copy_of_game(from: &str, commit: &str, dir: &PathBuf) -> Result<(), String> {
    // The same line ends on each system.
    let plain = ["-c", "core.autocrlf=false", "-c", "core.longpaths=true"];
    if !dir.join(".git").exists() {
        println!("Copying the game from {from} ...");
        let to = dir.display().to_string();
        run(Command::new("git").args(plain).args(["clone", "--quiet", "--no-checkout", from, &to]))?;
        for (k, v) in [("core.autocrlf", "false"), ("core.longpaths", "true")] {
            run(Command::new("git").current_dir(dir).args(["config", k, v]))?;
        }
    }
    let has = |d: &PathBuf| {
        Command::new("git")
            .current_dir(d)
            .args(["cat-file", "-e", &format!("{commit}^{{commit}}")])
            .output()
            .is_ok_and(|o| o.status.success())
    };
    if !has(dir) {
        // A clone beside the hub that is older than the patches.
        run(Command::new("git").current_dir(dir).args(["fetch", "--quiet", GAME, commit]))?;
    }
    run(Command::new("git").current_dir(dir).args(["checkout", "--quiet", "--force", "--detach", commit]))?;
    // The new files of an older run of the patches, not the built programs.
    run(Command::new("git").current_dir(dir).args(["clean", "--quiet", "-fd", "--", "rust"]))?;
    Ok(())
}

fn read(p: &Path) -> Result<String, String> {
    std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))
}

/// Runs a program, shows its errors, and gives what it printed.
fn run(c: &mut Command) -> Result<String, String> {
    let name = format!("{} {}", c.get_program().to_string_lossy(), {
        let a: Vec<_> = c.get_args().map(|a| a.to_string_lossy().into_owned()).collect();
        a.join(" ")
    });
    let out = c
        // The big files of the game are not needed.
        .env("GIT_LFS_SKIP_SMUDGE", "1")
        .stderr(std::process::Stdio::inherit())
        .output()
        .map_err(|e| format!("could not start {name}: {e}"))?;
    if !out.status.success() {
        return Err(format!("{name} failed"));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}
