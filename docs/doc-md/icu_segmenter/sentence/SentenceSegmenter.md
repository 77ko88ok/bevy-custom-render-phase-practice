**icu_segmenter > sentence > SentenceSegmenter**

# Module: sentence::SentenceSegmenter

## Contents

**Functions**

- [`as_borrowed`](#as_borrowed) - Constructs a borrowed version of this type for more efficient querying.
- [`new`](#new) - Constructs a [`SentenceSegmenterBorrowed`] with an invariant locale and compiled data.
- [`try_new`](#try_new) -  Constructs a [`SentenceSegmenter`] for a given options and using compiled data.

---

## icu_segmenter::sentence::SentenceSegmenter::as_borrowed

*Function*

Constructs a borrowed version of this type for more efficient querying.

Most useful methods for segmentation are on this type.

```rust
fn as_borrowed(self: &Self) -> SentenceSegmenterBorrowed
```



## icu_segmenter::sentence::SentenceSegmenter::new

*Function*

Constructs a [`SentenceSegmenterBorrowed`] with an invariant locale and compiled data.

✨ *Enabled with the `compiled_data` Cargo feature.*

[📚 Help choosing a constructor](icu_provider::constructors)

```rust
fn new(_options: SentenceBreakInvariantOptions) -> SentenceSegmenterBorrowed<'static>
```



## icu_segmenter::sentence::SentenceSegmenter::try_new

*Function*

 Constructs a [`SentenceSegmenter`] for a given options and using compiled data.

✨ *Enabled with the `compiled_data` Cargo feature.*

[📚 Help choosing a constructor](icu_provider::constructors)

```rust
fn try_new(options: SentenceBreakOptions) -> Result<Self, DataError>
```



