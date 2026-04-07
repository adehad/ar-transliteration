use phf::phf_map;

/// ALA-LC consonant mapping: Arabic character → Latin romanization
pub static CONSONANT_MAP: phf::Map<char, &'static str> = phf_map! {
    'ب' => "b",
    'ت' => "t",
    'ث' => "th",
    'ج' => "j",
    'ح' => "ḥ",
    'خ' => "kh",
    'د' => "d",
    'ذ' => "dh",
    'ر' => "r",
    'ز' => "z",
    'س' => "s",
    'ش' => "sh",
    'ص' => "ṣ",
    'ض' => "ḍ",
    'ط' => "ṭ",
    'ظ' => "ẓ",
    'ع' => "ʿ",
    'غ' => "gh",
    'ف' => "f",
    'ق' => "q",
    'ك' => "k",
    'ل' => "l",
    'م' => "m",
    'ن' => "n",
    'ه' => "h",
    'و' => "w",  // consonantal
    'ي' => "y",  // consonantal
};

/// The set of Latin digraphs produced by ALA-LC that could be false positives
pub const DIGRAPH_OUTPUTS: [&str; 5] = ["th", "kh", "dh", "sh", "gh"];

pub fn is_digraph_output(s: &str) -> bool {
    DIGRAPH_OUTPUTS.contains(&s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_consonant_map_basic() {
        assert_eq!(CONSONANT_MAP.get(&'ب'), Some(&"b"));
        assert_eq!(CONSONANT_MAP.get(&'ت'), Some(&"t"));
        assert_eq!(CONSONANT_MAP.get(&'ث'), Some(&"th"));
        assert_eq!(CONSONANT_MAP.get(&'ش'), Some(&"sh"));
    }

    #[test]
    fn test_consonant_map_emphatics() {
        assert_eq!(CONSONANT_MAP.get(&'ص'), Some(&"ṣ"));
        assert_eq!(CONSONANT_MAP.get(&'ض'), Some(&"ḍ"));
        assert_eq!(CONSONANT_MAP.get(&'ط'), Some(&"ṭ"));
        assert_eq!(CONSONANT_MAP.get(&'ظ'), Some(&"ẓ"));
        assert_eq!(CONSONANT_MAP.get(&'ح'), Some(&"ḥ"));
    }

    #[test]
    fn test_consonant_map_special_output() {
        // Ayn uses ʿ (U+02BF modifier letter left half ring)
        assert_eq!(CONSONANT_MAP.get(&'ع'), Some(&"ʿ"));
    }

    #[test]
    fn test_consonant_map_missing() {
        assert_eq!(CONSONANT_MAP.get(&'a'), None);
        assert_eq!(CONSONANT_MAP.get(&'َ'), None); // fathah is not a consonant
    }

    #[test]
    fn test_is_digraph_output() {
        assert!(is_digraph_output("th"));
        assert!(is_digraph_output("kh"));
        assert!(is_digraph_output("dh"));
        assert!(is_digraph_output("sh"));
        assert!(is_digraph_output("gh"));
        assert!(!is_digraph_output("b"));
        assert!(!is_digraph_output("ṣ"));
        assert!(!is_digraph_output("ab"));
    }
}
