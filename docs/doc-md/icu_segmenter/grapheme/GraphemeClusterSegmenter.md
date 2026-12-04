**icu_segmenter > grapheme > GraphemeClusterSegmenter**

# Module: grapheme::GraphemeClusterSegmenter

## Contents

**Functions**

- [`as_borrowed`](#as_borrowed) - Constructs a borrowed version of this type for more efficient querying.
- [`new`](#new) - Constructs a [`GraphemeClusterSegmenterBorrowed`] with an invariant locale from compiled data.

---

## icu_segmenter::grapheme::GraphemeClusterSegmenter::as_borrowed

*Function*

Constructs a borrowed version of this type for more efficient querying.

Most useful methods for segmentation are on this type.

```rust
fn as_borrowed(self: &Self) -> GraphemeClusterSegmenterBorrowed
```



## icu_segmenter::grapheme::GraphemeClusterSegmenter::new

*Function*

Constructs a [`GraphemeClusterSegmenterBorrowed`] with an invariant locale from compiled data.

✨ *Enabled with the `compiled_data` Cargo feature.*

[📚 Help choosing a constructor](icu_provider::constructors)

```rust
fn new() -> GraphemeClusterSegmenterBorrowed<'static>
```



