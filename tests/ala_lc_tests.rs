use ar_transliteration::{transliterate, TranslitConfig};

#[test]
fn test_basic_consonants_and_short_vowels() {
    let config = TranslitConfig::default();
    assert_eq!(transliterate("كَتَبَ", &config), "kataba");
}

#[test]
fn test_empty_string() {
    let config = TranslitConfig::default();
    assert_eq!(transliterate("", &config), "");
}

#[test]
fn test_non_arabic_passthrough() {
    let config = TranslitConfig::default();
    assert_eq!(transliterate("Hello", &config), "Hello");
}

#[test]
fn test_mixed_arabic_latin() {
    let config = TranslitConfig::default();
    assert_eq!(transliterate("Hello كَتَبَ", &config), "Hello kataba");
}
