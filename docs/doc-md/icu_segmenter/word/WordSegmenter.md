**icu_segmenter > word > WordSegmenter**

# Module: word::WordSegmenter

## Contents

**Functions**

- [`as_borrowed`](#as_borrowed) - Constructs a borrowed version of this type for more efficient querying.
- [`new_dictionary`](#new_dictionary) - Construct a [`WordSegmenter`] with an invariant locale and compiled dictionary data for
- [`new_for_non_complex_scripts`](#new_for_non_complex_scripts) - Construct a [`WordSegmenter`] with an invariant locale and no support for

---

## icu_segmenter::word::WordSegmenter::as_borrowed

*Function*

Constructs a borrowed version of this type for more efficient querying.

Most useful methods for segmentation are on this type.

```rust
fn as_borrowed(self: &Self) -> WordSegmenterBorrowed
```



## icu_segmenter::word::WordSegmenter::new_dictionary

*Function*

Construct a [`WordSegmenter`] with an invariant locale and compiled dictionary data for
complex scripts (Chinese, Japanese, Khmer, Lao, Myanmar, and Thai).

The dictionary model uses a list of words to determine appropriate breakpoints. It is
faster than the LSTM model but requires more data.

✨ *Enabled with the `compiled_data` Cargo feature.*

[📚 Help choosing a constructor](icu_provider::constructors)

# Examples

Behavior with complex scripts:

```
use icu::segmenter::{WordSegmenter, options::WordBreakInvariantOptions};

let th_str = "ทุกสองสัปดาห์";
let ja_str = "こんにちは世界";

let segmenter =
    WordSegmenter::new_dictionary(WordBreakInvariantOptions::default());

let th_bps = segmenter.segment_str(th_str).collect::<Vec<_>>();
let ja_bps = segmenter.segment_str(ja_str).collect::<Vec<_>>();

assert_eq!(th_bps, [0, 9, 18, 39]);
assert_eq!(ja_bps, [0, 15, 21]);
```

```rust
fn new_dictionary(options: WordBreakInvariantOptions) -> WordSegmenterBorrowed<'static>
```



## icu_segmenter::word::WordSegmenter::new_for_non_complex_scripts

*Function*

Construct a [`WordSegmenter`] with an invariant locale and no support for
scripts requiring complex context dependent word breaks (Chinese, Japanese, Khmer, Lao, Myanmar, and Thai).

✨ *Enabled with the `compiled_data` Cargo feature.*

[📚 Help choosing a constructor](icu_provider::constructors)

```rust
fn new_for_non_complex_scripts(_options: WordBreakInvariantOptions) -> WordSegmenterBorrowed<'static>
```



