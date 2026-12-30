//! Runs pairs of `git init` in one new folder, started together, and counts the errors.
use std::collections::BTreeMap;
use std::process::Command;
use std::sync::Barrier;
use std::{fs, thread};

fn main() {
    let base = std::env::args().nth(1).unwrap();
    let (mut failed, mut kinds) = (0_u32, BTreeMap::<String, u32>::new());
    for pair in 0..400 {
        let directory = format!("{base}/{pair}");
        fs::create_dir(&directory).unwrap();
        let barrier = Barrier::new(2);
        let init = || {
            barrier.wait();
            Command::new("git")
                .args(["init", "--quiet", "--initial-branch=develop", &directory])
                .output()
                .unwrap()
        };
        let outputs = thread::scope(|s| [s.spawn(init), s.spawn(init)].map(|t| t.join().unwrap()));
        failed += u32::from(outputs.iter().any(|output| !output.status.success()));
        for output in &outputs {
            for line in String::from_utf8_lossy(&output.stderr).replace(&directory, "<dir>").lines() {
                *kinds.entry(line.to_owned()).or_default() += 1;
            }
        }
    }
    println!("pairs=400 pairs_with_a_failure={failed}");
    for (line, count) in kinds {
        println!("{count:4} {line}");
    }
}
