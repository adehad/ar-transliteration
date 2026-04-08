use phf::phf_map;

/// Maps Arabic Presentation Forms (A & B) codepoints to their canonical equivalents.
/// Derived from https://github.com/adehad/pre-commit-hooks/blob/main/src/pre_commit_hooks/arabic_presentation_form/char_map.py
///
/// Each presentation form character (isolated, final, medial, initial) maps to
/// its canonical Arabic block equivalent (U+0600..U+06FF).
static PRESENTATION_FORM_MAP: phf::Map<char, &'static str> = phf_map! {
    // alif: isolated, final
    '\u{FE8D}' => "\u{0627}",
    '\u{FE8E}' => "\u{0627}",
    // ba: isolated, final, medial, initial
    '\u{FE8F}' => "\u{0628}",
    '\u{FE90}' => "\u{0628}",
    '\u{FE92}' => "\u{0628}",
    '\u{FE91}' => "\u{0628}",
    // ta: isolated, final, medial, initial
    '\u{FE95}' => "\u{062A}",
    '\u{FE96}' => "\u{062A}",
    '\u{FE98}' => "\u{062A}",
    '\u{FE97}' => "\u{062A}",
    // tha: isolated, final, medial, initial
    '\u{FE99}' => "\u{062B}",
    '\u{FE9A}' => "\u{062B}",
    '\u{FE9C}' => "\u{062B}",
    '\u{FE9B}' => "\u{062B}",
    // jim: isolated, final, medial, initial
    '\u{FE9D}' => "\u{062C}",
    '\u{FE9E}' => "\u{062C}",
    '\u{FEA0}' => "\u{062C}",
    '\u{FE9F}' => "\u{062C}",
    // ha (haa): isolated, final, medial, initial
    '\u{FEA1}' => "\u{062D}",
    '\u{FEA2}' => "\u{062D}",
    '\u{FEA4}' => "\u{062D}",
    '\u{FEA3}' => "\u{062D}",
    // kha: isolated, final, medial, initial
    '\u{FEA5}' => "\u{062E}",
    '\u{FEA6}' => "\u{062E}",
    '\u{FEA8}' => "\u{062E}",
    '\u{FEA7}' => "\u{062E}",
    // dal: isolated, final
    '\u{FEA9}' => "\u{062F}",
    '\u{FEAA}' => "\u{062F}",
    // dhal: isolated, final
    '\u{FEAB}' => "\u{0630}",
    '\u{FEAC}' => "\u{0630}",
    // ra: isolated, final
    '\u{FEAD}' => "\u{0631}",
    '\u{FEAE}' => "\u{0631}",
    // zayn: isolated, final
    '\u{FEAF}' => "\u{0632}",
    '\u{FEB0}' => "\u{0632}",
    // sin: isolated, final, medial, initial
    '\u{FEB1}' => "\u{0633}",
    '\u{FEB2}' => "\u{0633}",
    '\u{FEB4}' => "\u{0633}",
    '\u{FEB3}' => "\u{0633}",
    // shin: isolated, final, medial, initial
    '\u{FEB5}' => "\u{0634}",
    '\u{FEB6}' => "\u{0634}",
    '\u{FEB8}' => "\u{0634}",
    '\u{FEB7}' => "\u{0634}",
    // sad: isolated, final, medial, initial
    '\u{FEB9}' => "\u{0635}",
    '\u{FEBA}' => "\u{0635}",
    '\u{FEBC}' => "\u{0635}",
    '\u{FEBB}' => "\u{0635}",
    // dad: isolated, final, medial, initial
    '\u{FEBD}' => "\u{0636}",
    '\u{FEBE}' => "\u{0636}",
    '\u{FEC0}' => "\u{0636}",
    '\u{FEBF}' => "\u{0636}",
    // ta (emphatic): isolated, final, medial, initial
    '\u{FEC1}' => "\u{0637}",
    '\u{FEC2}' => "\u{0637}",
    '\u{FEC4}' => "\u{0637}",
    '\u{FEC3}' => "\u{0637}",
    // za (emphatic): isolated, final, medial, initial
    '\u{FEC5}' => "\u{0638}",
    '\u{FEC6}' => "\u{0638}",
    '\u{FEC8}' => "\u{0638}",
    '\u{FEC7}' => "\u{0638}",
    // ayn: isolated, final, medial, initial
    '\u{FEC9}' => "\u{0639}",
    '\u{FECA}' => "\u{0639}",
    '\u{FECC}' => "\u{0639}",
    '\u{FECB}' => "\u{0639}",
    // ghayn: isolated, final, medial, initial
    '\u{FECD}' => "\u{063A}",
    '\u{FECE}' => "\u{063A}",
    '\u{FED0}' => "\u{063A}",
    '\u{FECF}' => "\u{063A}",
    // fa: isolated, final, medial, initial
    '\u{FED1}' => "\u{0641}",
    '\u{FED2}' => "\u{0641}",
    '\u{FED4}' => "\u{0641}",
    '\u{FED3}' => "\u{0641}",
    // qaf: isolated, final, medial, initial
    '\u{FED5}' => "\u{0642}",
    '\u{FED6}' => "\u{0642}",
    '\u{FED8}' => "\u{0642}",
    '\u{FED7}' => "\u{0642}",
    // kaf: isolated, final, medial, initial
    '\u{FED9}' => "\u{0643}",
    '\u{FEDA}' => "\u{0643}",
    '\u{FEDC}' => "\u{0643}",
    '\u{FEDB}' => "\u{0643}",
    // lam: isolated, final, medial, initial
    '\u{FEDD}' => "\u{0644}",
    '\u{FEDE}' => "\u{0644}",
    '\u{FEE0}' => "\u{0644}",
    '\u{FEDF}' => "\u{0644}",
    // mim: isolated, final, medial, initial
    '\u{FEE1}' => "\u{0645}",
    '\u{FEE2}' => "\u{0645}",
    '\u{FEE4}' => "\u{0645}",
    '\u{FEE3}' => "\u{0645}",
    // nun: isolated, final, medial, initial
    '\u{FEE5}' => "\u{0646}",
    '\u{FEE6}' => "\u{0646}",
    '\u{FEE8}' => "\u{0646}",
    '\u{FEE7}' => "\u{0646}",
    // ha: isolated, final, medial, initial
    '\u{FEE9}' => "\u{0647}",
    '\u{FEEA}' => "\u{0647}",
    '\u{FEEC}' => "\u{0647}",
    '\u{FEEB}' => "\u{0647}",
    // waw: isolated, final
    '\u{FEED}' => "\u{0648}",
    '\u{FEEE}' => "\u{0648}",
    // ya: isolated, final, medial, initial (Forms-B variants)
    '\u{FEF1}' => "\u{064A}",
    '\u{FEF2}' => "\u{064A}",
    '\u{FEF4}' => "\u{064A}",
    '\u{FEF3}' => "\u{064A}",
    // alif maqsura presentation forms (ya without dots)
    '\u{FEEF}' => "\u{0649}",
    '\u{FEF0}' => "\u{0649}",
    // alif with hamza below (Forms-B)
    '\u{FE87}' => "\u{0625}",
    // hamza (Forms-B)
    '\u{FE80}' => "\u{0621}",
    // lam-alif ligature (Forms-B) → expands to two chars
    '\u{FEFC}' => "\u{0644}\u{0627}",
    // ta marbuta: isolated, final
    '\u{FE93}' => "\u{0629}",
    '\u{FE94}' => "\u{0629}",
    // alif with hamza above: isolated, final
    '\u{FE83}' => "\u{0623}",
    '\u{FE84}' => "\u{0623}",
    // alif with hamza below: final form
    '\u{FE88}' => "\u{0625}",
    // alif maddah: isolated, final
    '\u{FE81}' => "\u{0622}",
    '\u{FE82}' => "\u{0622}",
    // waw with hamza: isolated, final
    '\u{FE85}' => "\u{0624}",
    '\u{FE86}' => "\u{0624}",
    // ya with hamza: isolated, final, medial, initial
    '\u{FE89}' => "\u{0626}",
    '\u{FE8A}' => "\u{0626}",
    '\u{FE8C}' => "\u{0626}",
    '\u{FE8B}' => "\u{0626}",
    // lam-alif ligature variants
    '\u{FEF5}' => "\u{0644}\u{0622}",  // lam + alif maddah (isolated)
    '\u{FEF6}' => "\u{0644}\u{0622}",  // lam + alif maddah (final)
    '\u{FEF7}' => "\u{0644}\u{0623}",  // lam + alif hamza above (isolated)
    '\u{FEF8}' => "\u{0644}\u{0623}",  // lam + alif hamza above (final)
    '\u{FEF9}' => "\u{0644}\u{0625}",  // lam + alif hamza below (isolated)
    '\u{FEFA}' => "\u{0644}\u{0625}",  // lam + alif hamza below (final)
    '\u{FEFB}' => "\u{0644}\u{0627}",  // lam + alif (isolated)
    // Presentation Forms-B: diacritics
    '\u{FE70}' => "\u{064B}",  // fathatan isolated
    '\u{FE71}' => "\u{0640}\u{064B}",  // tatweel + fathatan
    '\u{FE72}' => "\u{064C}",  // dammatan isolated
    '\u{FE74}' => "\u{064D}",  // kasratan isolated
    '\u{FE76}' => "\u{064E}",  // fathah isolated
    '\u{FE77}' => "\u{0640}\u{064E}",  // tatweel + fathah
    '\u{FE78}' => "\u{064F}",  // dammah isolated
    '\u{FE79}' => "\u{0640}\u{064F}",  // tatweel + dammah
    '\u{FE7A}' => "\u{0650}",  // kasrah isolated
    '\u{FE7B}' => "\u{0640}\u{0650}",  // tatweel + kasrah
    '\u{FE7C}' => "\u{0651}",  // shaddah isolated
    '\u{FE7D}' => "\u{0640}\u{0651}",  // tatweel + shaddah
    '\u{FE7E}' => "\u{0652}",  // sukun isolated
    '\u{FE7F}' => "\u{0640}\u{0652}",  // tatweel + sukun
};

/// Normalize Arabic Presentation Forms to their canonical Unicode equivalents.
///
/// Replaces characters from Arabic Presentation Forms-A (U+FB50..U+FDFF) and
/// Forms-B (U+FE70..U+FEFF) with their standard Arabic block counterparts.
/// Characters not in the presentation form ranges pass through unchanged.
pub fn normalize_presentation_forms(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    for c in input.chars() {
        if let Some(&canonical) = PRESENTATION_FORM_MAP.get(&c) {
            result.push_str(canonical);
        } else {
            result.push(c);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_passthrough_canonical_arabic() {
        let input = "\u{0628}\u{064E}\u{0627}\u{0628}"; // باب in canonical
        assert_eq!(normalize_presentation_forms(input), input);
    }

    #[test]
    fn test_passthrough_latin() {
        assert_eq!(normalize_presentation_forms("hello"), "hello");
    }

    #[test]
    fn test_normalize_ba_forms() {
        // isolated ba → canonical ba
        assert_eq!(normalize_presentation_forms("\u{FE8F}"), "\u{0628}");
        // final ba
        assert_eq!(normalize_presentation_forms("\u{FE90}"), "\u{0628}");
        // initial ba
        assert_eq!(normalize_presentation_forms("\u{FE91}"), "\u{0628}");
        // medial ba
        assert_eq!(normalize_presentation_forms("\u{FE92}"), "\u{0628}");
    }

    #[test]
    fn test_normalize_lam_alif_ligature() {
        // lam-alif ligature → lam + alif
        assert_eq!(normalize_presentation_forms("\u{FEFC}"), "\u{0644}\u{0627}");
    }

    #[test]
    fn test_normalize_hamza() {
        assert_eq!(normalize_presentation_forms("\u{FE80}"), "\u{0621}");
    }

    #[test]
    fn test_normalize_diacritics() {
        // fathah presentation form
        assert_eq!(normalize_presentation_forms("\u{FE76}"), "\u{064E}");
        // shaddah presentation form
        assert_eq!(normalize_presentation_forms("\u{FE7C}"), "\u{0651}");
    }

    #[test]
    fn test_normalize_mixed_text() {
        // Mix of presentation forms and canonical: ﺑ (initial ba) + canonical fathah + ﺎ (final alif) + ﺏ (isolated ba)
        let input = "\u{FE91}\u{064E}\u{FE8E}\u{FE8F}";
        let expected = "\u{0628}\u{064E}\u{0627}\u{0628}";
        assert_eq!(normalize_presentation_forms(input), expected);
    }

    #[test]
    fn test_normalize_alif_maqsura_forms() {
        assert_eq!(normalize_presentation_forms("\u{FEEF}"), "\u{0649}");
        assert_eq!(normalize_presentation_forms("\u{FEF0}"), "\u{0649}");
    }

    #[test]
    fn test_normalize_lam_alif_maddah_ligature() {
        // lam + alif maddah ligature
        assert_eq!(normalize_presentation_forms("\u{FEF5}"), "\u{0644}\u{0622}");
    }
}
