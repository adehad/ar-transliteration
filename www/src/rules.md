# Processing Rules

This page documents the transliteration rules and their priority order. The engine iterates over the input characters with lookahead, applying rules in the order listed below.

## Rule Priority Order

For each character in the input, the following rules are checked in order:

1. **Taṭwīl (U+0640):** Skip entirely. The taṭwīl (kashida) is a typographic elongation character with no phonetic value.

2. **Shaddah (U+0651):** Double the previous consonant in the output. If the previous output was a digraph (e.g., `sh`), double the full digraph (`shsh`). **Exception:** When a sun letter immediately following `al-` carries shaddah, the shaddah is consumed by the `al-` rule and does NOT produce doubling. This is because the shaddah represents the phonetically assimilated lam, not a true geminate. Example: `الشَّمْس` produces `al-shams`, not `al-shshams`.

3. **Short vowels (U+064E, U+0650, U+064F):** Check if followed by alif/waw/ya to form a long vowel or diphthong:
   - Fatḥah + alif produces `ā`
   - Kasrah + yāʼ produces `ī`
   - Ḍammah + wāw produces `ū`
   - Fatḥah + wāw + sukūn produces `aw`
   - Fatḥah + yāʼ + sukūn produces `ay`
   - Otherwise, emit the short vowel alone (`a`, `i`, or `u`).

4. **Sukūn (U+0652):** Skip. Marks the absence of a vowel.

5. **Tanwīn (U+064B, U+064C, U+064D):** Skip if `romanize_tanwin` is false (the default in strict ALA-LC mode). Otherwise emit `an`, `un`, or `in`.

6. **Superscript alif (U+0670):** Emit `ā`.

7. **Tāʼ marbūṭah (U+0629):** If the tāʼ marbūṭah carries any short vowel diacritic (fatḥah, kasrah, ḍammah), always emit `t` (a voweled tāʼ marbūṭah is never pausal). Otherwise, emit `t` if the next non-whitespace character is Arabic (construct state heuristic), else `h`.

8. **Alif maqṣūrah (U+0649):** Emit `ā`.

9. **Alif maddah (U+0622):** Emit `ā` word-initially, `ʼā` medially.

10. **Hamzah (U+0621, U+0623, U+0625, U+0624, U+0626):** Skip if at word-start. Emit `ʼ` (modifier letter apostrophe, U+02BC) medially or finally. Carrier letters (alif, waw, ya) are not independently represented.

11. **Definite article (ال):** Detect lam preceded by alif (U+0627) or alif waslah (U+0671).
    - The following sun letter's shaddah (if present) is consumed by this rule.
    - If `assimilate_sun_letters` is false: emit `al-` and let the following consonant be processed normally.
    - If `assimilate_sun_letters` is true and next letter is a sun letter: replace the `l` with the sun letter's romanization and emit a hyphen. The following sun letter and its shaddah are consumed. Examples: `الشَّمْس` produces `ash-shams`; `التَّمْر` produces `at-tamr`.
    - If `assimilate_sun_letters` is true but next letter is a moon letter: emit `al-` as normal.
    - Sun letters: ت ث د ذ ر ز س ش ص ض ط ظ ل ن
    - **Special case:** The word الله (Allah) always produces `allāh` regardless of assimilation configuration.

12. **Regular consonants:** Look up in the character map, emit the romanization.

13. **Alif (U+0627):** Context-dependent. If preceded by a fatḥah, it is part of the long vowel `ā` (already handled in rule 3). If part of `al-` (handled in rule 11). Otherwise, may represent a glottal stop or be a seat for hamza.

14. **Wāw (U+0648) / Yāʼ (U+064A):** Context-dependent. If preceded by the matching short vowel, part of a long vowel (handled in rule 3). If preceded by fatḥah and followed by sukūn, part of a diphthong (handled in rule 3). Otherwise, consonantal `w` or `y`.

15. **Non-Arabic characters:** Pass through to output unchanged (Latin letters, digits, punctuation, whitespace, emoji, etc.).

## Definite Article Handling

The definite article in Arabic is `ال` (alif-lam). In ALA-LC romanization:

- The article is always written as `al-` with a hyphen, regardless of the following consonant, in strict mode.
- When `assimilate_sun_letters` is enabled, the `l` assimilates to match the following sun letter (e.g., `ash-shams` instead of `al-shams`).
- Moon letters never cause assimilation: `al-qamar` remains `al-qamar`.

## Shaddah Doubling Behavior

The shaddah (U+0651) indicates gemination (doubling) of a consonant:

- Simple consonants are doubled: `م` + shaddah produces `mm`.
- Digraphs are doubled in full: `ش` + shaddah produces `shsh`.
- **Exception:** Shaddah on a sun letter immediately after `al-` is consumed by the article rule and does not produce doubling.

## Digraph Disambiguation

When two adjacent consonants from separate Arabic characters would form a false digraph, the engine inserts the prime symbol `ʹ` (U+02B9) between them.

For example, `ت` (t) followed by `ه` (h) are two separate consonants, not the digraph `th` (which represents `ث`). The output becomes `tʹh` to avoid ambiguity.

Digraphs subject to this rule: `th`, `kh`, `dh`, `sh`, `gh`.

**Detection mechanism:** The engine tracks where each emitted consonant segment starts. A genuine digraph is emitted as a single segment from one Arabic character. A false digraph arises when two separate characters produce output that concatenates into what looks like a digraph. In that case, the prime symbol is inserted.

## Capitalization

The engine outputs **lowercase** by default. Capitalization is the caller's responsibility. The WASM demo page does not apply capitalization. This avoids the engine needing to detect proper nouns, sentence boundaries, or other context that varies by use case.
