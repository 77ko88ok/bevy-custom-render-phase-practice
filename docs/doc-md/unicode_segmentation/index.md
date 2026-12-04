# unicode_segmentation

Iterators which split strings on Grapheme Cluster, Word, or Sentence boundaries, according
to the [Unicode Standard Annex #29](https://www.unicode.org/reports/tr29/) rules.

```rust
use unicode_segmentation::UnicodeSegmentation;

fn main() {
    let s = "a̐éö̲\r\n";
    let g = s.graphemes(true).collect::<Vec<&str>>();
    let b: &[_] = &["a̐", "é", "ö̲", "\r\n"];
    assert_eq!(g, b);

    let s = "The quick (\"brown\") fox can't jump 32.3 feet, right?";
    let w = s.unicode_words().collect::<Vec<&str>>();
    let b: &[_] = &["The", "quick", "brown", "fox", "can't", "jump", "32.3", "feet", "right"];
    assert_eq!(w, b);

    let s = "The quick (\"brown\")  fox";
    let w = s.split_word_bounds().collect::<Vec<&str>>();
    let b: &[_] = &["The", " ", "quick", " ", "(", "\"", "brown", "\"", ")", "  ", "fox"];
    assert_eq!(w, b);
}
```

# no_std

unicode-segmentation does not depend on libstd, so it can be used in crates
with the `#![no_std]` attribute.

# crates.io

You can use this package in your project by adding the following
to your `Cargo.toml`:

```toml
[dependencies]
unicode-segmentation = "1"
```

## Modules

### [`unicode_segmentation`](unicode_segmentation.md)

*1 trait*

### [`grapheme`](grapheme.md)

*1 enum, 3 structs*

### [`sentence`](sentence.md)

*3 structs*

### [`tables`](tables.md)

*1 constant*

### [`word`](word.md)

*4 structs*

