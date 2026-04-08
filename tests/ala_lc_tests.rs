use ar_transliteration::{normalize_presentation_forms, transliterate, TranslitConfig};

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

#[test]
fn test_long_vowel_aa() {
    let config = TranslitConfig::default();
    assert_eq!(transliterate("كَاتِب", &config), "kātib");
}

#[test]
fn test_long_vowel_ii() {
    let config = TranslitConfig::default();
    assert_eq!(transliterate("كَبِير", &config), "kabīr");
}

#[test]
fn test_long_vowel_uu() {
    let config = TranslitConfig::default();
    assert_eq!(transliterate("نُور", &config), "nūr");
}

#[test]
fn test_diphthong_aw() {
    let config = TranslitConfig::default();
    assert_eq!(transliterate("يَوْم", &config), "yawm");
}

#[test]
fn test_diphthong_ay() {
    let config = TranslitConfig::default();
    assert_eq!(transliterate("بَيْت", &config), "bayt");
}

#[test]
fn test_consonantal_ya_not_long_vowel() {
    let config = TranslitConfig::default();
    assert_eq!(transliterate("بِيَد", &config), "biyad");
}

#[test]
fn test_consonantal_waw_not_long_vowel() {
    let config = TranslitConfig::default();
    assert_eq!(transliterate("قُوَّة", &config), "quwwah");
}

#[test]
fn test_shaddah_doubling() {
    let config = TranslitConfig::default();
    assert_eq!(transliterate("مُحَمَّد", &config), "muḥammad");
}

#[test]
fn test_shaddah_on_digraph() {
    let config = TranslitConfig::default();
    // مَشَّا — shaddah on shin doubles the digraph "sh" to "shsh"
    // The final hamza (ء) won't be handled yet, so expected output may have it missing
    // Just test up to the shaddah behavior
    let result = transliterate("مَشَّا", &config);
    assert_eq!(result, "mashshā");
}

#[test]
fn test_al_prefix_strict() {
    let config = TranslitConfig::default();
    assert_eq!(transliterate("الشَّمْس", &config), "al-shams");
}

#[test]
fn test_al_prefix_assimilated() {
    let config = TranslitConfig {
        assimilate_sun_letters: true,
        ..Default::default()
    };
    assert_eq!(transliterate("الشَّمْس", &config), "ash-shams");
}

#[test]
fn test_al_prefix_assimilated_single_char() {
    let config = TranslitConfig {
        assimilate_sun_letters: true,
        ..Default::default()
    };
    assert_eq!(transliterate("التَّمْر", &config), "at-tamr");
}

#[test]
fn test_al_prefix_moon_letter() {
    let config = TranslitConfig {
        assimilate_sun_letters: true,
        ..Default::default()
    };
    assert_eq!(transliterate("القَمَر", &config), "al-qamar");
}

#[test]
fn test_allah_special_case() {
    let config = TranslitConfig::default();
    assert_eq!(transliterate("ٱللَّه", &config), "allāh");
}

#[test]
fn test_initial_hamza_omitted() {
    let config = TranslitConfig::default();
    assert_eq!(transliterate("أَحْمَد", &config), "aḥmad");
}

#[test]
fn test_medial_hamza() {
    let config = TranslitConfig::default();
    assert_eq!(transliterate("مَسْأَلَة", &config), "masʼalah");
}

#[test]
fn test_ta_marbuta_pausal() {
    let config = TranslitConfig::default();
    assert_eq!(transliterate("مَدِينَة", &config), "madīnah");
}

#[test]
fn test_ta_marbuta_construct() {
    let config = TranslitConfig::default();
    assert_eq!(
        transliterate("مَدِينَةُ القَاهِرَة", &config),
        "madīnat al-qāhirah"
    );
}

#[test]
fn test_alif_maqsura() {
    let config = TranslitConfig::default();
    assert_eq!(transliterate("مُوسَى", &config), "mūsā");
}

#[test]
fn test_alif_maddah_initial() {
    let config = TranslitConfig::default();
    assert_eq!(transliterate("آمَن", &config), "āman");
}

#[test]
fn test_alif_maddah_medial() {
    let config = TranslitConfig::default();
    assert_eq!(transliterate("قُرْآن", &config), "qurʼān");
}

#[test]
fn test_tanwin_skipped_by_default() {
    let config = TranslitConfig::default();
    assert_eq!(transliterate("كِتَابًا", &config), "kitāb");
}

#[test]
fn test_tanwin_romanized() {
    let config = TranslitConfig {
        romanize_tanwin: true,
        ..Default::default()
    };
    assert_eq!(transliterate("كِتَابًا", &config), "kitāban");
}

#[test]
fn test_tanwin_kasratan() {
    let config = TranslitConfig {
        romanize_tanwin: true,
        ..Default::default()
    };
    assert_eq!(transliterate("كِتَابٍ", &config), "kitābin");
}

#[test]
fn test_digraph_disambiguation() {
    let config = TranslitConfig::default();
    assert_eq!(transliterate("أَكْرَمَتْهَا", &config), "akramatʹhā");
}

// --- Integration tests: bismi allāhi (alif waṣla + Allah special case) ---
#[test]
fn test_bismi_allahi() {
    let config = TranslitConfig::default();
    // ٱللَّهِ triggers the Allah special case: alif waṣla + lam + lam → "allāh"
    // The trailing kasrah on hā produces "i", yielding "allāhi"
    assert_eq!(transliterate("بِسْمِ ٱللَّهِ", &config), "bismi allāhi");
}

// --- Non-Arabic passthrough with shaddah ---
#[test]
fn test_mixed_arabic_latin_with_shaddah() {
    let config = TranslitConfig::default();
    assert_eq!(transliterate("Hello مُحَمَّد", &config), "Hello muḥammad");
}

// --- Tatweel stripped ---
#[test]
fn test_tatweel_stripped() {
    let config = TranslitConfig::default();
    assert_eq!(transliterate("كَـتَـبَ", &config), "kataba");
}

// --- All 27 consonants with fathah ---
#[test]
fn test_all_consonants_with_fathah() {
    let config = TranslitConfig::default();
    let cases: &[(&str, &str)] = &[
        ("بَ", "ba"),
        ("تَ", "ta"),
        ("ثَ", "tha"),
        ("جَ", "ja"),
        ("حَ", "ḥa"),
        ("خَ", "kha"),
        ("دَ", "da"),
        ("ذَ", "dha"),
        ("رَ", "ra"),
        ("زَ", "za"),
        ("سَ", "sa"),
        ("شَ", "sha"),
        ("صَ", "ṣa"),
        ("ضَ", "ḍa"),
        ("طَ", "ṭa"),
        ("ظَ", "ẓa"),
        ("عَ", "ʿa"),
        ("غَ", "gha"),
        ("فَ", "fa"),
        ("قَ", "qa"),
        ("كَ", "ka"),
        ("لَ", "la"),
        ("مَ", "ma"),
        ("نَ", "na"),
        ("هَ", "ha"),
        ("وَ", "wa"),
        ("يَ", "ya"),
    ];
    for &(arabic, expected) in cases {
        assert_eq!(
            transliterate(arabic, &config),
            expected,
            "Failed for Arabic input: {arabic}",
        );
    }
}

// --- Arabic Presentation Forms tests ---

#[test]
fn test_presentation_form_basic_word() {
    let config = TranslitConfig::default();
    // "kataba" using presentation forms: ﻛَﺘَﺐَ
    // initial kaf + fathah + medial ta + fathah + final ba + fathah
    let input = "\u{FEDB}\u{064E}\u{FE98}\u{064E}\u{FE90}\u{064E}";
    assert_eq!(transliterate(input, &config), "kataba");
}

#[test]
fn test_presentation_form_lam_alif_ligature() {
    // lam-alif ligature ﻼ should be normalized to lam + alif
    // which then participates in al- prefix detection
    assert_eq!(normalize_presentation_forms("\u{FEFC}"), "\u{0644}\u{0627}");
}

#[test]
fn test_presentation_form_all_positional_ba() {
    let config = TranslitConfig::default();
    // All four positional forms of ba should transliterate identically
    let forms = ["\u{FE8F}", "\u{FE90}", "\u{FE91}", "\u{FE92}"];
    for form in forms {
        let input = format!("{form}\u{064E}"); // ba + fathah
        assert_eq!(
            transliterate(&input, &config),
            "ba",
            "Failed for ba presentation form: U+{:04X}",
            form.chars().next().unwrap() as u32
        );
    }
}

#[test]
fn test_presentation_form_hamza() {
    let config = TranslitConfig::default();
    // Presentation form hamza ﺀ (U+FE80) should work like canonical hamza
    // Medial hamza should produce ʼ
    let input = "\u{0628}\u{064E}\u{FE80}\u{064E}\u{0633}".to_string();
    let result = transliterate(&input, &config);
    assert!(
        result.contains('\u{02BC}'),
        "Expected hamza mark in: {result}"
    );
}

#[test]
fn test_presentation_form_mixed_with_canonical() {
    let config = TranslitConfig::default();
    // Mix presentation form ba (initial) with canonical fathah + canonical alif + canonical ba
    let input = "\u{FE91}\u{064E}\u{0627}\u{0628}";
    assert_eq!(transliterate(input, &config), "bāb");
}

#[test]
fn test_presentation_form_diacritics() {
    let config = TranslitConfig::default();
    // Presentation form fathah (U+FE76) should work like canonical fathah
    let input = "\u{0628}\u{FE76}"; // canonical ba + presentation form fathah
    assert_eq!(transliterate(input, &config), "ba");
}

#[test]
fn test_presentation_form_shaddah() {
    let config = TranslitConfig::default();
    // Presentation form shaddah (U+FE7C) should double consonants
    let input = "\u{0645}\u{064F}\u{062D}\u{064E}\u{0645}\u{FE7C}\u{064E}\u{062F}"; // muhammad with pres. form shaddah
    assert_eq!(transliterate(input, &config), "muḥammad");
}

#[test]
fn test_presentation_form_ta_marbuta() {
    let config = TranslitConfig::default();
    // Presentation form ta marbuta (U+FE94, final form)
    let input = "\u{0645}\u{064E}\u{062F}\u{0650}\u{064A}\u{0646}\u{064E}\u{FE94}";
    assert_eq!(transliterate(input, &config), "madīnah");
}

#[test]
fn test_presentation_form_full_sentence() {
    let config = TranslitConfig::default();
    // "al-kitāb" using presentation forms for definite article
    // Use lam-alif ligature (U+FEFB) won't work for al- prefix since it's one char...
    // Instead use presentation form alif (isolated) + lam (initial) + kaf etc.
    // alif isolated + lam initial + kaf medial + fathah + ta medial + fathah + alif + ba final
    let input = "\u{FE8D}\u{FEDF}\u{FEDB}\u{064E}\u{FE98}\u{064E}\u{0627}\u{FE90}";
    assert_eq!(transliterate(input, &config), "al-katāb");
}
