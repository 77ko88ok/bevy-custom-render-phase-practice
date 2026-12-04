**icu_segmenter > word > WordBreakIterator**

# Module: word::WordBreakIterator

## Contents

**Functions**

- [`iter_with_word_type`](#iter_with_word_type) - Returns an iterator over pairs of boundary position and word type.
- [`word_type`](#word_type) - Returns the word type of the segment preceding the current boundary.

---

## icu_segmenter::word::WordBreakIterator::iter_with_word_type

*Function*

Returns an iterator over pairs of boundary position and word type.

```rust
fn iter_with_word_type(self: Self) -> WordBreakIteratorWithWordType<'data, 's, Y>
```



## icu_segmenter::word::WordBreakIterator::word_type

*Function*

Returns the word type of the segment preceding the current boundary.

```rust
fn word_type(self: &Self) -> WordType
```



