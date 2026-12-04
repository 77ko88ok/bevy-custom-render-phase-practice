**icu_segmenter > indices**

# Module: indices

## Contents

**Structs**

- [`Latin1Indices`](#latin1indices) - Similar to [`core::str::CharIndices`] for Latin-1 strings, represented as `[u8]`.
- [`Utf16Indices`](#utf16indices) - Similar to [`core::str::CharIndices`] for UTF-16 strings, represented as `[u16]`.

---

## icu_segmenter::indices::Latin1Indices

*Struct*

Similar to [`core::str::CharIndices`] for Latin-1 strings, represented as `[u8]`.

Contrary to [`core::str::CharIndices`], the second element of the
[`Iterator::Item`] is a [`u8`], representing a Unicode scalar value in the
range U+0000–U+00FF.

**Generic Parameters:**
- 'a



## icu_segmenter::indices::Utf16Indices

*Struct*

Similar to [`core::str::CharIndices`] for UTF-16 strings, represented as `[u16]`.

Contrary to [`core::str::CharIndices`], the second element of the
[`Iterator::Item`] is a Unicode code point represented by a [`u32`],
rather than a Unicode scalar value represented by a [`char`], because this
iterator preserves unpaired surrogates.

**Generic Parameters:**
- 'a



