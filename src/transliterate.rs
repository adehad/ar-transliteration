use crate::mapping::{is_digraph_output, CONSONANT_MAP};
use crate::normalize::normalize_presentation_forms;
use crate::unicode::*;

#[derive(Default)]
pub struct TranslitConfig {
    pub romanize_tanwin: bool,
    pub assimilate_sun_letters: bool,
}

pub fn transliterate(input: &str, config: &TranslitConfig) -> String {
    // Normalize Arabic Presentation Forms to canonical equivalents before processing
    let normalized = normalize_presentation_forms(input);
    let mut result = String::with_capacity(normalized.len());
    let chars: Vec<char> = normalized.chars().collect();
    let len = chars.len();
    let mut pos = 0;
    let mut last_segment_start: usize = 0;
    let mut in_al_prefix = false;
    let mut at_word_start = true;
    let mut last_consonant_start: usize = 0;
    let mut last_consonant_end: usize = 0;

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

        // Rule 11: Definite article (al-) detection — only at word start
        if at_word_start && (c == ALIF || c == ALIF_WASLA) && pos + 1 < len && chars[pos + 1] == LAM
        {
            // Allah special case: alif + lam + lam (الله / ٱلله)
            // Full pattern: alif + lam + lam + [fathah] + [shaddah] + ha → "allāh"
            if pos + 2 < len && chars[pos + 2] == LAM {
                result.push_str("allāh");
                last_segment_start = result.len();
                pos += 3; // consume alif + lam + lam
                          // consume trailing diacritics and ha
                while pos < len && is_diacritic(chars[pos]) {
                    pos += 1;
                }
                // consume the ha if present
                if pos < len && chars[pos] == '\u{0647}' {
                    pos += 1;
                }
                at_word_start = false;
                continue;
            }

            // Sun letter assimilation
            if config.assimilate_sun_letters && pos + 2 < len && is_sun_letter(chars[pos + 2]) {
                if let Some(&roman) = CONSONANT_MAP.get(&chars[pos + 2]) {
                    result.push('a');
                    result.push_str(roman);
                    result.push('-');
                    last_segment_start = result.len();
                    result.push_str(roman);
                    pos += 3; // consume alif + lam + sun letter
                              // consume following shaddah (may have vowel diacritics between)
                              // pattern: sun_letter [short_vowel] shaddah
                    if pos < len && chars[pos] == SHADDAH {
                        pos += 1;
                    } else if pos + 1 < len
                        && is_short_vowel(chars[pos])
                        && chars[pos + 1] == SHADDAH
                    {
                        // vowel before shaddah: consume the shaddah, leave vowel for normal processing
                        // Swap: process the shaddah now, let the vowel be handled next
                        // Actually: just skip the shaddah at pos+1
                        let vowel_pos = pos;
                        pos += 1; // skip to shaddah
                        pos += 1; // skip shaddah
                                  // Now re-process the vowel by rewinding
                                  // Instead, handle the vowel inline
                        let vowel = chars[vowel_pos];
                        if vowel == FATHAH {
                            if pos < len && (chars[pos] == ALIF || chars[pos] == ALIF_MAQSURA) {
                                last_segment_start = result.len();
                                result.push('ā');
                                pos += 1;
                            } else {
                                last_segment_start = result.len();
                                result.push('a');
                            }
                        } else if vowel == KASRAH {
                            if pos < len && chars[pos] == YA {
                                let ya_followed = pos + 1 < len && is_short_vowel(chars[pos + 1]);
                                if !ya_followed {
                                    last_segment_start = result.len();
                                    result.push('ī');
                                    pos += 1;
                                } else {
                                    last_segment_start = result.len();
                                    result.push('i');
                                }
                            } else {
                                last_segment_start = result.len();
                                result.push('i');
                            }
                        } else if vowel == DAMMAH {
                            if pos < len && chars[pos] == WAW {
                                let waw_followed = pos + 1 < len && is_short_vowel(chars[pos + 1]);
                                if !waw_followed {
                                    last_segment_start = result.len();
                                    result.push('ū');
                                    pos += 1;
                                } else {
                                    last_segment_start = result.len();
                                    result.push('u');
                                }
                            } else {
                                last_segment_start = result.len();
                                result.push('u');
                            }
                        }
                    }
                    at_word_start = false;
                    continue;
                }
            }

            // Non-assimilating / moon letter
            result.push_str("al-");
            last_segment_start = result.len();
            pos += 2; // consume alif + lam
            in_al_prefix = true;
            at_word_start = false;
            continue;
        }

        // Rule 5: Tanwīn handling
        if is_tanwin(c) {
            if config.romanize_tanwin {
                let tanwin_str = match c {
                    FATHATAN => "an",
                    DAMMATAN => "un",
                    KASRATAN => "in",
                    _ => unreachable!(),
                };
                last_segment_start = result.len();
                result.push_str(tanwin_str);
                at_word_start = false;
            }
            // Special case: FATHATAN followed by ALIF — skip the alif (silent alif of tanwīn)
            if c == FATHATAN && pos + 1 < len && chars[pos + 1] == ALIF {
                pos += 2; // skip tanwin + alif
            } else {
                pos += 1;
            }
            continue;
        }

        // Rule 6: Superscript alif → ā
        if c == SUPERSCRIPT_ALIF {
            last_segment_start = result.len();
            result.push('ā');
            at_word_start = false;
            pos += 1;
            continue;
        }

        // Rule 7: Tā marbūṭa
        if c == TA_MARBUTA {
            last_segment_start = result.len();
            if pos + 1 < len && is_short_vowel(chars[pos + 1]) {
                // Next char is a short vowel (case ending on tā marbūṭa) → construct state
                result.push('t');
                pos += 1; // consume the short vowel (case ending)
            } else {
                // Look ahead past whitespace for next non-whitespace char
                let mut look = pos + 1;
                while look < len && chars[look].is_whitespace() {
                    look += 1;
                }
                if look < len && is_arabic(chars[look]) {
                    result.push('t');
                } else {
                    result.push('h');
                }
            }
            at_word_start = false;
            pos += 1;
            continue;
        }

        // Rule 8: Alif maqṣūra → ā
        if c == ALIF_MAQSURA {
            last_segment_start = result.len();
            result.push('ā');
            at_word_start = false;
            pos += 1;
            continue;
        }

        // Rule 9: Alif maddah
        if c == ALIF_MADDAH {
            last_segment_start = result.len();
            if at_word_start {
                result.push('ā');
            } else {
                result.push(HAMZA_LATIN);
                result.push('ā');
            }
            at_word_start = false;
            pos += 1;
            continue;
        }

        // Rule 10: Hamza
        if is_hamza(c) {
            if !at_word_start {
                last_segment_start = result.len();
                result.push(HAMZA_LATIN);
            }
            at_word_start = false;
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
                if pos < len && (chars[pos] == ALIF || chars[pos] == ALIF_MAQSURA) {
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
            if pos + 1 < len && (chars[pos + 1] == ALIF || chars[pos + 1] == ALIF_MAQSURA) {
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
            // Digraph disambiguation: if this single-char output combined with
            // the previous consonant segment looks like a digraph, insert PRIME
            if latin.len() == 1
                && last_consonant_end == result.len()
                && last_consonant_end > last_consonant_start
            {
                let prev_segment = &result[last_consonant_start..last_consonant_end];
                let mut combined = String::from(prev_segment);
                combined.push_str(latin);
                if is_digraph_output(&combined) {
                    result.push(PRIME);
                }
            }
            last_segment_start = result.len();
            last_consonant_start = result.len();
            result.push_str(latin);
            last_consonant_end = result.len();
            at_word_start = false;
            pos += 1;
            continue;
        }

        // Rule 15: Non-Arabic characters pass through
        if !is_arabic(c) {
            last_segment_start = result.len();
            result.push(c);
            at_word_start = c.is_whitespace();
            pos += 1;
            continue;
        }

        // Unhandled Arabic characters: skip silently
        pos += 1;
    }

    result
}
