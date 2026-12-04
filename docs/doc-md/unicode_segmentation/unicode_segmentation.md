**unicode_segmentation**

# Module: unicode_segmentation

## Contents

**Traits**

- [`UnicodeSegmentation`](#unicodesegmentation) - Methods for segmenting strings according to

---

## unicode_segmentation::UnicodeSegmentation

*Trait*

Methods for segmenting strings according to
[Unicode Standard Annex #29](http://www.unicode.org/reports/tr29/).

**Methods:**

- `graphemes`: Returns an iterator over the [grapheme clusters][graphemes] of `self`.
- `grapheme_indices`: Returns an iterator over the grapheme clusters of `self` and their
- `unicode_words`: Returns an iterator over the words of `self`, separated on
- `unicode_word_indices`: Returns an iterator over the words of `self`, separated on
- `split_word_bounds`: Returns an iterator over substrings of `self` separated on
- `split_word_bound_indices`: Returns an iterator over substrings of `self`, split on UAX#29 word boundaries,
- `unicode_sentences`: Returns an iterator over substrings of `self` separated on
- `split_sentence_bounds`: Returns an iterator over substrings of `self` separated on
- `split_sentence_bound_indices`: Returns an iterator over substrings of `self`, split on UAX#29 sentence boundaries,



