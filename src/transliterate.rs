use crate::mapping::CONSONANT_MAP;
use crate::unicode::*;

#[derive(Default)]
pub struct TranslitConfig {
    pub romanize_tanwin: bool,
    pub assimilate_sun_letters: bool,
}

pub fn transliterate(input: &str, _config: &TranslitConfig) -> String {
    let mut result = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let len = chars.len();
    let mut pos = 0;

    while pos < len {
        let c = chars[pos];

        // Rule 1: Skip tatweel
        if c == TATWEEL {
            pos += 1;
            continue;
        }

        // Rule 4: Skip sukun
        if c == SUKUN {
            pos += 1;
            continue;
        }

        // Rule 3: Short vowels with lookahead for long vowels and diphthongs
        if c == FATHAH {
            // Fathah + Alif → ā
            if pos + 1 < len && chars[pos + 1] == ALIF {
                result.push('ā');
                pos += 2;
                continue;
            }
            // Fathah + Waw + Sukun → aw
            if pos + 2 < len && chars[pos + 1] == WAW && chars[pos + 2] == SUKUN {
                result.push_str("aw");
                pos += 3;
                continue;
            }
            // Fathah + Ya + Sukun → ay
            if pos + 2 < len && chars[pos + 1] == YA && chars[pos + 2] == SUKUN {
                result.push_str("ay");
                pos += 3;
                continue;
            }
            // Plain short fathah
            result.push('a');
            pos += 1;
            continue;
        }

        if c == KASRAH {
            // Kasrah + Ya → ī, but only if Ya is NOT followed by a short vowel
            if pos + 1 < len && chars[pos + 1] == YA {
                let ya_followed_by_short_vowel = pos + 2 < len && is_short_vowel(chars[pos + 2]);
                if !ya_followed_by_short_vowel {
                    result.push('ī');
                    pos += 2;
                    continue;
                }
            }
            // Plain short kasrah
            result.push('i');
            pos += 1;
            continue;
        }

        if c == DAMMAH {
            // Dammah + Waw → ū, but only if Waw is NOT followed by a short vowel
            if pos + 1 < len && chars[pos + 1] == WAW {
                let waw_followed_by_short_vowel = pos + 2 < len && is_short_vowel(chars[pos + 2]);
                if !waw_followed_by_short_vowel {
                    result.push('ū');
                    pos += 2;
                    continue;
                }
            }
            // Plain short dammah
            result.push('u');
            pos += 1;
            continue;
        }

        // Rule 12: Consonant lookup
        if let Some(&latin) = CONSONANT_MAP.get(&c) {
            result.push_str(latin);
            pos += 1;
            continue;
        }

        // Rule 15: Non-Arabic characters pass through
        if !is_arabic(c) {
            result.push(c);
            pos += 1;
            continue;
        }

        // Unhandled Arabic characters: skip silently
        pos += 1;
    }

    result
}
