//! A count past its range is refused, never clamped or wrapped (founder-rulings.md, 2026-12-23: "Typed error returns"): no source line
//! of the engine, the store, the seal or the sealer calls an arithmetic that gives a number where there is none. Tests use no assert
//! macro (clippy.toml): each returns `Result<(), Failure>` (`support::failure`).

use std::fs;
use std::path::Path;
use support::failure::Failure;

/// The starts of the names of the calls that clamp a number at its end, turn it over, or turn it over and say so.
const CLAMPING: [&str; 3] = [".saturating_", ".wrapping_", ".overflowing_"];

/// The line a file's test module begins at: what stands after it is a test's own, not the engine's.
const TESTS: &str = "#[cfg(test)]";

/// Each clamping call of `source`, by its line; a comment calls nothing.
fn clamps(shown: &str, source: &str) -> Vec<String> {
    let engine = source.lines().take_while(|line| line.trim() != TESTS);
    (1_usize..)
        .zip(engine)
        .filter(|(_at, line)| !line.trim_start().starts_with("//") && CLAMPING.iter().any(|call| line.contains(call)))
        .map(|(at, line)| format!("{shown}:{at}: {}", line.trim()))
        .collect()
}

/// Each clamping call of every source file under `dir`.
fn under(dir: &Path, found: &mut Vec<String>) -> Result<usize, Failure> {
    let mut read = 0_usize;
    for entry in fs::read_dir(dir).map_err(|why| Failure::file(dir, why))? {
        let path = entry.map_err(|why| Failure::file(dir, why))?.path();
        let more = if path.is_dir() {
            under(&path, found)?
        } else {
            let source = fs::read_to_string(&path).map_err(|why| Failure::file(&path, why))?;
            found.extend(clamps(&path.display().to_string(), &source));
            1
        };
        read = read.checked_add(more).ok_or(Failure::overflow("more files than a count holds"))?;
    }
    Ok(read)
}

#[test]
fn enforced_no_count_of_the_engine_the_store_the_seal_or_the_sealer_is_clamped() -> Result<(), Failure> {
    let mut found = Vec::new();
    for member in ["engine", "store", "seal", "sealer"] {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(member).join("src");
        if under(&source, &mut found)? == 0 {
            return Err(Failure::missing("a source file read under this member's src", &member));
        }
    }
    found.sort();
    if found.is_empty() { Ok(()) } else { Err(Failure::standing("the clamping calls", &found)) }
}

/// The control: a planted call of each kind is found at its line; a comment, a checked call and a test's own line are not.
#[test]
fn control_every_planted_clamp_is_found_at_its_line() -> Result<(), Failure> {
    let planted = "let a = b.saturating_add(1);\n// c.wrapping_add(1)\nlet d = e.wrapping_mul(2);\nlet f = g.checked_add(1);\nlet (h, i) = j.overflowing_sub(1);\n#[cfg(test)]\nlet k = l.saturating_sub(1);\n";
    let want: Vec<String> = ["planted:1: let a = b.saturating_add(1);", "planted:3: let d = e.wrapping_mul(2);", "planted:5: let (h, i) = j.overflowing_sub(1);"]
        .iter()
        .map(|line| (*line).to_owned())
        .collect();
    let got = clamps("planted", planted);
    if got == want { Ok(()) } else { Err(Failure::unequal("the clamping calls found in the planted source", &want, &got)) }
}
