use wasm_bindgen::prelude::*;

pub mod mapping;
pub mod normalize;
pub mod transliterate;
pub mod unicode;

pub use normalize::normalize_presentation_forms;
pub use transliterate::{transliterate, TranslitConfig};

#[wasm_bindgen]
pub fn arabic_to_latin(text: &str, romanize_tanwin: bool, assimilate_sun_letters: bool) -> String {
    let config = TranslitConfig {
        romanize_tanwin,
        assimilate_sun_letters,
    };
    transliterate(text, &config)
}
