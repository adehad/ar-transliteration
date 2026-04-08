use std::env;
use std::path::Path;
use std::process::{Child, Command};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use notify::{EventKind, RecursiveMode, Watcher};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let task = args.first().map(|s| s.as_str()).unwrap_or("help");

    match task {
        "install-tools" => install_tools(),
        "build-wasm" => build_wasm(),
        "build-site" => build_site(),
        "serve" => serve(),
        _ => print_help(),
    }
}

fn install_tools() {
    run("cargo", &["install", "wasm-pack", "mdbook"]);
}

fn build_wasm() {
    run("wasm-pack", &["build", "--target", "web", "--release"]);
}

fn copy_assets() {
    let book = Path::new("www/book");
    copy_dir("pkg", &book.join("pkg"));
}

fn build_site() {
    build_wasm();
    run("mdbook", &["build", "www"]);
    copy_assets();
}

fn wait_for_book_build() {
    let index = Path::new("www/book/index.html");
    for _ in 0..60 {
        if index.exists() {
            // Extra pause to let mdbook finish writing all files
            std::thread::sleep(Duration::from_millis(500));
            return;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    eprintln!("[xtask] Warning: timed out waiting for mdbook build");
}

fn serve() {
    // Build WASM first, but let mdbook serve handle its own build
    build_wasm();

    // Start mdbook serve (does its own initial build + watches www/src/ for markdown)
    let mut mdbook = spawn("mdbook", &["serve", "www", "--open"]);

    // Wait for mdbook's initial build to complete, then copy WASM pkg into output
    wait_for_book_build();
    copy_assets();
    eprintln!("[xtask] Assets copied to www/book/");

    // Watch source assets AND www/src/ (mdbook rebuilds wipe pkg/ from output)
    let (tx, rx) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
        if let Ok(event) = res {
            if matches!(
                event.kind,
                EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
            ) {
                let _ = tx.send(());
            }
        }
    })
    .expect("Failed to create file watcher");

    // Source assets: re-copy when they change
    watcher
        .watch(Path::new("pkg"), RecursiveMode::Recursive)
        .expect("Failed to watch pkg/");
    watcher
        .watch(
            Path::new("www/transliterator.js"),
            RecursiveMode::NonRecursive,
        )
        .expect("Failed to watch transliterator.js");
    watcher
        .watch(Path::new("www/style.css"), RecursiveMode::NonRecursive)
        .expect("Failed to watch style.css");
    // mdbook source: when markdown changes, mdbook rebuilds and wipes pkg/ from output
    watcher
        .watch(Path::new("www/src"), RecursiveMode::Recursive)
        .expect("Failed to watch www/src/");

    eprintln!("[xtask] Watching for asset and mdbook source changes...");

    let debounce = Duration::from_secs(2);
    loop {
        if rx.recv().is_err() {
            break;
        }
        // Debounce: wait for activity to settle (mdbook rebuild takes time)
        let deadline = Instant::now() + debounce;
        loop {
            match rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                Ok(()) => {}
                Err(mpsc::RecvTimeoutError::Timeout) => break,
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
            if Instant::now() >= deadline {
                break;
            }
        }

        eprintln!("[xtask] Change detected, re-copying assets to www/book/...");
        copy_assets();
    }

    let _ = mdbook.wait();
}

fn print_help() {
    eprintln!("Usage: cargo xtask <COMMAND>");
    eprintln!();
    eprintln!("Commands:");
    eprintln!("  install-tools  Install wasm-pack and mdbook");
    eprintln!("  build-wasm     Build the WASM package");
    eprintln!("  build-site     Build WASM + mdBook site");
    eprintln!("  serve          Build and serve locally");
}

fn run(cmd: &str, args: &[&str]) {
    let status = Command::new(cmd)
        .args(args)
        .status()
        .unwrap_or_else(|e| panic!("Failed to run {cmd}: {e}"));
    if !status.success() {
        std::process::exit(status.code().unwrap_or(1));
    }
}

fn spawn(cmd: &str, args: &[&str]) -> Child {
    Command::new(cmd)
        .args(args)
        .spawn()
        .unwrap_or_else(|e| panic!("Failed to spawn {cmd}: {e}"))
}

fn copy_dir(src: impl AsRef<Path>, dst: impl AsRef<Path>) {
    let src = src.as_ref();
    let dst = dst.as_ref();
    if dst.exists() {
        std::fs::remove_dir_all(dst).ok();
    }
    std::fs::create_dir_all(dst).unwrap();
    for entry in std::fs::read_dir(src).unwrap() {
        let entry = entry.unwrap();
        let ty = entry.file_type().unwrap();
        let dest = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir(entry.path(), dest);
        } else {
            std::fs::copy(entry.path(), dest).unwrap();
        }
    }
}
