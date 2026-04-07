# ALA-LC Character Mapping

This page documents the full character mapping used by the ALA-LC (American Library of Congress) Arabic romanization standard.

## Consonants

| Arabic | Unicode | ALA-LC |
|--------|---------|--------|
| ب | U+0628 | b |
| ت | U+062A | t |
| ث | U+062B | th |
| ج | U+062C | j |
| ح | U+062D | ḥ |
| خ | U+062E | kh |
| د | U+062F | d |
| ذ | U+0630 | dh |
| ر | U+0631 | r |
| ز | U+0632 | z |
| س | U+0633 | s |
| ش | U+0634 | sh |
| ص | U+0635 | ṣ |
| ض | U+0636 | ḍ |
| ط | U+0637 | ṭ |
| ظ | U+0638 | ẓ |
| ع | U+0639 | ʿ (modifier letter left half ring, U+02BF) |
| غ | U+063A | gh |
| ف | U+0641 | f |
| ق | U+0642 | q |
| ك | U+0643 | k |
| ل | U+0644 | l |
| م | U+0645 | m |
| ن | U+0646 | n |
| ه | U+0647 | h |
| و | U+0648 | w (consonantal) |
| ي | U+064A | y (consonantal) |

> **Note on emphatic and deep consonants:** The letters ص (ṣ), ض (ḍ), ط (ṭ), and ظ (ẓ) are emphatic consonants represented with underdot diacritics. The letters ح (ḥ) and ع (ʿ) are pharyngeal consonants. These special Latin characters are part of the ALA-LC standard and must be preserved exactly.

## Short Vowels

| Diacritic | Name | Unicode | ALA-LC |
|-----------|------|---------|--------|
| فتحة | fatḥah | U+064E | a |
| كسرة | kasrah | U+0650 | i |
| ضمة | ḍammah | U+064F | u |

## Long Vowels

| Pattern | ALA-LC |
|---------|--------|
| fatḥah + alif (َا) | ā |
| kasrah + yāʼ (ِي) | ī |
| ḍammah + wāw (ُو) | ū |

## Diphthongs

| Pattern | ALA-LC |
|---------|--------|
| fatḥah + wāw + sukūn (َوْ) | aw |
| fatḥah + yāʼ + sukūn (َيْ) | ay |

## Tanwīn

Tanwīn (nunation) is optionally romanized depending on configuration. In strict ALA-LC mode, tanwīn is not represented.

| Diacritic | Name | Unicode | ALA-LC |
|-----------|------|---------|--------|
| فتحتان | fatḥatān | U+064B | an |
| ضمتان | ḍammatān | U+064C | un |
| كسرتان | kasratān | U+064D | in |

## Special Characters

| Arabic | Name | Unicode | ALA-LC |
|--------|------|---------|--------|
| ء | hamzah | U+0621 | ʼ (modifier letter apostrophe, U+02BC; medial/final only; omitted word-initially) |
| أ | alif with hamzah above | U+0623 | hamza rules apply |
| إ | alif with hamzah below | U+0625 | hamza rules apply |
| ؤ | wāw with hamzah | U+0624 | hamza rules apply |
| ئ | yāʼ with hamzah | U+0626 | hamza rules apply |
| آ | alif maddah | U+0622 | ā (initial) or ʼā (medial) |
| ة | tāʼ marbūṭah | U+0629 | h (pausal) or t (construct state) |
| ى | alif maqṣūrah | U+0649 | ā |
| ا | alif | U+0627 | context-dependent: part of long vowel ā, part of al-, or standalone |
| ٱ | alif waṣlah | U+0671 | not independently represented; recognized as part of al- detection |

## Other Diacritics

| Diacritic | Name | Unicode | ALA-LC |
|-----------|------|---------|--------|
| سكون | sukūn | U+0652 | not represented |
| شدة | shaddah | U+0651 | doubles the consonant |
| ألف خنجرية | superscript alif | U+0670 | ā |
| تطويل | taṭwīl | U+0640 | not represented (skipped) |
