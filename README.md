# ar-transliteration

ALA-LC Arabic-to-Latin transliteration library with WASM support.

## Usage

Add as a Rust dependency:

```toml
[dependencies]
ar-transliteration = "0.1"
```

```rust
use ar_transliteration::transliterate;

let result = transliterate("مكتبة", true);
```

A WASM build is also available for use in the browser.

## Local Development

Prerequisites: [Rust](https://rustup.rs/), [wasm-pack](https://rustwasm.github.io/wasm-pack/), and [mdBook](https://rust-lang.github.io/mdBook/).

```sh
# Install tools (one-time)
cargo xtask install-tools

# Build the WASM package + docs site
cargo xtask build-site

# Build and serve locally with live reload
cargo xtask serve
```

## Documentation

Full documentation — including the character mapping table, processing rules, and an interactive transliterator — is available at the [docs site](https://adehad.github.io/ar-transliteration/) (built from [`www/`](www/)).
