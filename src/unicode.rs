// Constants for Arabic Unicode codepoints

// Diacritics
pub const FATHAH: char = '\u{064E}'; // U+064E
pub const KASRAH: char = '\u{0650}'; // U+0650
pub const DAMMAH: char = '\u{064F}'; // U+064F
pub const SUKUN: char = '\u{0652}'; // U+0652
pub const SHADDAH: char = '\u{0651}'; // U+0651
pub const FATHATAN: char = '\u{064B}'; // U+064B
pub const DAMMATAN: char = '\u{064C}'; // U+064C
pub const KASRATAN: char = '\u{064D}'; // U+064D
pub const SUPERSCRIPT_ALIF: char = '\u{0670}'; // U+0670
pub const TATWEEL: char = '\u{0640}'; // U+0640

// Special characters
pub const ALIF: char = '\u{0627}'; // U+0627
pub const ALIF_WASLA: char = '\u{0671}'; // U+0671
pub const ALIF_MADDAH: char = '\u{0622}'; // U+0622
pub const ALIF_HAMZA_ABOVE: char = '\u{0623}'; // U+0623
pub const ALIF_HAMZA_BELOW: char = '\u{0625}'; // U+0625
pub const WAW_HAMZA: char = '\u{0624}'; // U+0624
pub const YA_HAMZA: char = '\u{0626}'; // U+0626
pub const HAMZA: char = '\u{0621}'; // U+0621
pub const TA_MARBUTA: char = '\u{0629}'; // U+0629
pub const ALIF_MAQSURA: char = '\u{0649}'; // U+0649
pub const WAW: char = '\u{0648}'; // U+0648
pub const YA: char = '\u{064A}'; // U+064A
pub const LAM: char = '\u{0644}'; // U+0644

// Output special characters
pub const AYN_LATIN: char = '\u{02BF}'; // U+02BF modifier letter left half ring
pub const HAMZA_LATIN: char = '\u{02BC}'; // U+02BC modifier letter apostrophe
pub const PRIME: char = '\u{02B9}'; // U+02B9 modifier letter prime

// Sun letters
pub const SUN_LETTERS: [char; 14] = [
    '\u{062A}', // ta
    '\u{062B}', // tha
    '\u{062F}', // dal
    '\u{0630}', // dhal
    '\u{0631}', // ra
    '\u{0632}', // zayn
    '\u{0633}', // sin
    '\u{0634}', // shin
    '\u{0635}', // sad
    '\u{0636}', // dad
    '\u{0637}', // ta (emphatic)
    '\u{0638}', // za (emphatic)
    '\u{0644}', // lam
    '\u{0646}', // nun
];

pub fn is_short_vowel(c: char) -> bool {
    matches!(c, FATHAH | KASRAH | DAMMAH)
}

pub fn is_tanwin(c: char) -> bool {
    matches!(c, FATHATAN | DAMMATAN | KASRATAN)
}

pub fn is_hamza(c: char) -> bool {
    matches!(
        c,
        HAMZA | ALIF_HAMZA_ABOVE | ALIF_HAMZA_BELOW | WAW_HAMZA | YA_HAMZA
    )
}

pub fn is_sun_letter(c: char) -> bool {
    SUN_LETTERS.contains(&c)
}

pub fn is_arabic(c: char) -> bool {
    matches!(c, '\u{0600}'..='\u{06FF}' | '\u{0750}'..='\u{077F}' | '\u{FB50}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFF}')
}

pub fn is_diacritic(c: char) -> bool {
    is_short_vowel(c) || is_tanwin(c) || matches!(c, SUKUN | SHADDAH | SUPERSCRIPT_ALIF)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_short_vowel() {
        assert!(is_short_vowel(FATHAH));
        assert!(is_short_vowel(KASRAH));
        assert!(is_short_vowel(DAMMAH));
        assert!(!is_short_vowel('a'));
        assert!(!is_short_vowel(SHADDAH));
    }

    #[test]
    fn test_is_tanwin() {
        assert!(is_tanwin(FATHATAN));
        assert!(is_tanwin(DAMMATAN));
        assert!(is_tanwin(KASRATAN));
        assert!(!is_tanwin(FATHAH));
    }

    #[test]
    fn test_is_hamza() {
        assert!(is_hamza(HAMZA));
        assert!(is_hamza(ALIF_HAMZA_ABOVE));
        assert!(is_hamza(ALIF_HAMZA_BELOW));
        assert!(is_hamza(WAW_HAMZA));
        assert!(is_hamza(YA_HAMZA));
        assert!(!is_hamza(ALIF));
    }

    #[test]
    fn test_is_sun_letter() {
        assert!(is_sun_letter('\u{062A}')); // ta
        assert!(is_sun_letter('\u{0634}')); // shin
        assert!(is_sun_letter('\u{0644}')); // lam
        assert!(!is_sun_letter('\u{0628}')); // ba - moon letter
        assert!(!is_sun_letter('\u{0642}')); // qaf - moon letter
    }

    #[test]
    fn test_is_arabic() {
        assert!(is_arabic('\u{0628}')); // ba
        assert!(is_arabic(FATHAH));
        assert!(!is_arabic('a'));
        assert!(!is_arabic('1'));
    }
}
