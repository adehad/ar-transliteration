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
