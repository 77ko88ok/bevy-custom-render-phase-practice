**icu_segmenter > line > LineSegmenter**

# Module: line::LineSegmenter

## Contents

**Functions**

- [`as_borrowed`](#as_borrowed) - Constructs a borrowed version of this type for more efficient querying.
- [`new_dictionary`](#new_dictionary) - Constructs a [`LineSegmenter`] with an invariant locale, custom [`LineBreakOptions`], and
- [`new_for_non_complex_scripts`](#new_for_non_complex_scripts) - Constructs a [`LineSegmenter`] with an invariant locale, custom [`LineBreakOptions`], and

---

## icu_segmenter::line::LineSegmenter::as_borrowed

*Function*

Constructs a borrowed version of this type for more efficient querying.

Most useful methods for segmentation are on this type.

```rust
fn as_borrowed(self: &Self) -> LineSegmenterBorrowed
```



## icu_segmenter::line::LineSegmenter::new_dictionary

*Function*

Constructs a [`LineSegmenter`] with an invariant locale, custom [`LineBreakOptions`], and
compiled dictionary data for complex scripts (Khmer, Lao, Myanmar, and Thai).

The dictionary model uses a list of words to determine appropriate breakpoints. It is
faster than the LSTM model but requires more data.

✨ *Enabled with the `compiled_data` Cargo feature.*

[📚 Help choosing a constructor](icu_provider::constructors)

```rust
fn new_dictionary(options: LineBreakOptions) -> LineSegmenterBorrowed<'static>
```



## icu_segmenter::line::LineSegmenter::new_for_non_complex_scripts

*Function*

Constructs a [`LineSegmenter`] with an invariant locale, custom [`LineBreakOptions`], and
no support for scripts requiring complex context dependent line breaks (Khmer, Lao, Myanmar, Thai).

✨ *Enabled with the `compiled_data` Cargo feature.*

[📚 Help choosing a constructor](icu_provider::constructors)

```rust
fn new_for_non_complex_scripts(options: LineBreakOptions) -> LineSegmenterBorrowed<'static>
```



