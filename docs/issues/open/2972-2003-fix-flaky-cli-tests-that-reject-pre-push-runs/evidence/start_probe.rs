//! Starts a script from many threads. Modes: `write` (each thread writes its script), `link` (each
//! thread links to one existing script), `lock` (as `write`, with a lock around "write" and "start").
use std::fs::{self, Permissions};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::process::{Command, Stdio};
use std::sync::RwLock;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::thread;

static LOCK: RwLock<()> = RwLock::new(());
static OK: AtomicU32 = AtomicU32::new(0);
static BUSY: AtomicU32 = AtomicU32::new(0);
static OTHER: AtomicU32 = AtomicU32::new(0);
const SCRIPT: &str = "#!/bin/sh\nexit 0\n";

fn write_script(path: &str) {
    fs::write(path, SCRIPT).unwrap();
    fs::set_permissions(path, Permissions::from_mode(0o755)).unwrap();
}

fn main() {
    let mode = std::env::args().nth(1).unwrap();
    // Absolute, because the target of a link is resolved from the folder of the link.
    let base = fs::canonicalize(std::env::args().nth(2).unwrap()).unwrap();
    let base = base.to_str().unwrap().to_owned();
    let shared = format!("{base}/shared");
    write_script(&shared); // no other thread exists yet
    thread::scope(|scope| {
        for t in 0..32 {
            let (mode, base, shared) = (&mode, &base, &shared);
            scope.spawn(move || {
                for i in 0..200 {
                    let directory = format!("{base}/{t}-{i}");
                    fs::create_dir(&directory).unwrap();
                    let script = format!("{directory}/gh");
                    match mode.as_str() {
                        "write" => write_script(&script),
                        "link" => symlink(shared, &script).unwrap(),
                        "lock" => {
                            let _guard = LOCK.write().unwrap();
                            write_script(&script);
                        }
                        other => panic!("unknown mode {other}"),
                    }
                    let guard = (mode == "lock").then(|| LOCK.read().unwrap());
                    let started = Command::new(&script).stdout(Stdio::null()).spawn();
                    drop(guard);
                    match started {
                        Ok(mut child) => {
                            child.wait().unwrap();
                            OK.fetch_add(1, Relaxed);
                        }
                        Err(error) if error.raw_os_error() == Some(26) => {
                            if BUSY.fetch_add(1, Relaxed) == 0 {
                                println!("first error: {error}");
                            }
                        }
                        Err(_) => {
                            OTHER.fetch_add(1, Relaxed);
                        }
                    }
                }
            });
        }
    });
    println!("{mode}: started={OK:?} text_file_busy={BUSY:?} other={OTHER:?}");
}
