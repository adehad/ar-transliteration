use std::env;
use std::path::Path;
use std::process::Command;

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

fn build_site() {
    build_wasm();
    run("mdbook", &["build", "www"]);

    let book = Path::new("www/book");
    copy_dir("pkg", &book.join("pkg"));
    copy_file("www/transliterator.js", &book.join("transliterator.js"));
    copy_file("www/style.css", &book.join("style.css"));
}

fn serve() {
    build_site();
    run("mdbook", &["serve", "www", "--open"]);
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

fn copy_file(src: impl AsRef<Path>, dst: impl AsRef<Path>) {
    std::fs::copy(src.as_ref(), dst.as_ref())
        .unwrap_or_else(|e| panic!("Failed to copy {}: {e}", src.as_ref().display()));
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
