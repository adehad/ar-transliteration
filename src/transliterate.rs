use crate::mapping::CONSONANT_MAP;
use crate::unicode::*;

#[derive(Default)]
pub struct TranslitConfig {
    pub romanize_tanwin: bool,
    pub assimilate_sun_letters: bool,
}

pub fn transliterate(input: &str, _config: &TranslitConfig) -> String {
    let mut result = String::with_capacity(input.len());

    for ch in input.chars() {
        // Rule 1: Skip tatweel
        if ch == TATWEEL {
            continue;
        }

        // Rule 4: Skip sukun
        if ch == SUKUN {
            continue;
        }

        // Rule 3 (basic): Short vowels
        if ch == FATHAH {
            result.push('a');
            continue;
        }
        if ch == KASRAH {
            result.push('i');
            continue;
        }
        if ch == DAMMAH {
            result.push('u');
            continue;
        }

        // Rule 12: Consonant lookup
        if let Some(&latin) = CONSONANT_MAP.get(&ch) {
            result.push_str(latin);
            continue;
        }

        // Rule 15: Non-Arabic characters pass through
        if !is_arabic(ch) {
            result.push(ch);
            continue;
        }

        // Unhandled Arabic characters: skip silently
    }

    result
}
