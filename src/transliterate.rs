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
    let mut last_segment_start: usize = 0;
    let mut in_al_prefix = false; // will be used in Task 8

    while pos < len {
        let c = chars[pos];

        // Rule 1: Skip tatweel
        if c == TATWEEL {
            pos += 1;
            continue;
        }

        // Rule 2: Shaddah (consonant doubling)
        if c == SHADDAH {
            if in_al_prefix {
                // Sun letter assimilation: consume without doubling
                in_al_prefix = false;
            } else {
                // Double the last segment (consonant/digraph)
                let segment = result[last_segment_start..].to_string();
                result.push_str(&segment);
            }
            pos += 1;
            continue;
        }

        // Rule 4: Skip sukun
        if c == SUKUN {
            pos += 1;
            continue;
        }

        // Helper: check if a short vowel is followed by shaddah.
        // If so, we need to handle shaddah first (double the consonant),
        // then process the vowel with lookahead past the shaddah.
        if is_short_vowel(c) && pos + 1 < len && chars[pos + 1] == SHADDAH {
            // Double the last consonant segment first
            if in_al_prefix {
                in_al_prefix = false;
            } else {
                let segment = result[last_segment_start..].to_string();
                result.push_str(&segment);
            }
            // Consume the shaddah
            pos += 1; // skip past the vowel char to shaddah
            pos += 1; // skip past the shaddah
                      // Now process the vowel with lookahead from current pos
            if c == FATHAH {
                if pos < len && chars[pos] == ALIF {
                    last_segment_start = result.len();
                    result.push('ā');
                    pos += 1;
                    continue;
                }
                if pos + 1 < len && chars[pos] == WAW && chars[pos + 1] == SUKUN {
                    last_segment_start = result.len();
                    result.push_str("aw");
                    pos += 2;
                    continue;
                }
                if pos + 1 < len && chars[pos] == YA && chars[pos + 1] == SUKUN {
                    last_segment_start = result.len();
                    result.push_str("ay");
                    pos += 2;
                    continue;
                }
                last_segment_start = result.len();
                result.push('a');
                continue;
            }
            if c == KASRAH {
                if pos < len && chars[pos] == YA {
                    let ya_followed_by_short_vowel =
                        pos + 1 < len && is_short_vowel(chars[pos + 1]);
                    if !ya_followed_by_short_vowel {
                        last_segment_start = result.len();
                        result.push('ī');
                        pos += 1;
                        continue;
                    }
                }
                last_segment_start = result.len();
                result.push('i');
                continue;
            }
            if c == DAMMAH {
                if pos < len && chars[pos] == WAW {
                    let waw_followed_by_short_vowel =
                        pos + 1 < len && is_short_vowel(chars[pos + 1]);
                    if !waw_followed_by_short_vowel {
                        last_segment_start = result.len();
                        result.push('ū');
                        pos += 1;
                        continue;
                    }
                }
                last_segment_start = result.len();
                result.push('u');
                continue;
            }
            continue;
        }

        // Rule 3: Short vowels with lookahead for long vowels and diphthongs
        if c == FATHAH {
            // Fathah + Alif → ā
            if pos + 1 < len && chars[pos + 1] == ALIF {
                last_segment_start = result.len();
                result.push('ā');
                pos += 2;
                continue;
            }
            // Fathah + Waw + Sukun → aw
            if pos + 2 < len && chars[pos + 1] == WAW && chars[pos + 2] == SUKUN {
                last_segment_start = result.len();
                result.push_str("aw");
                pos += 3;
                continue;
            }
            // Fathah + Ya + Sukun → ay
            if pos + 2 < len && chars[pos + 1] == YA && chars[pos + 2] == SUKUN {
                last_segment_start = result.len();
                result.push_str("ay");
                pos += 3;
                continue;
            }
            // Plain short fathah
            last_segment_start = result.len();
            result.push('a');
            pos += 1;
            continue;
        }

        if c == KASRAH {
            // Kasrah + Ya → ī, but only if Ya is NOT followed by a short vowel
            if pos + 1 < len && chars[pos + 1] == YA {
                let ya_followed_by_short_vowel = pos + 2 < len && is_short_vowel(chars[pos + 2]);
                if !ya_followed_by_short_vowel {
                    last_segment_start = result.len();
                    result.push('ī');
                    pos += 2;
                    continue;
                }
            }
            // Plain short kasrah
            last_segment_start = result.len();
            result.push('i');
            pos += 1;
            continue;
        }

        if c == DAMMAH {
            // Dammah + Waw → ū, but only if Waw is NOT followed by a short vowel
            if pos + 1 < len && chars[pos + 1] == WAW {
                let waw_followed_by_short_vowel = pos + 2 < len && is_short_vowel(chars[pos + 2]);
                if !waw_followed_by_short_vowel {
                    last_segment_start = result.len();
                    result.push('ū');
                    pos += 2;
                    continue;
                }
            }
            // Plain short dammah
            last_segment_start = result.len();
            result.push('u');
            pos += 1;
            continue;
        }

        // Rule 12: Consonant lookup
        if let Some(&latin) = CONSONANT_MAP.get(&c) {
            last_segment_start = result.len();
            result.push_str(latin);
            pos += 1;
            continue;
        }

        // Rule 15: Non-Arabic characters pass through
        if !is_arabic(c) {
            last_segment_start = result.len();
            result.push(c);
            pos += 1;
            continue;
        }

        // Unhandled Arabic characters: skip silently
        pos += 1;
    }

    result
}
