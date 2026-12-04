**read_fonts > FontRef**

# Module: FontRef

## Contents

**Functions**

- [`from_index`](#from_index) - Creates a new reference to an in-memory font at the specified index

---

## read_fonts::FontRef::from_index

*Function*

Creates a new reference to an in-memory font at the specified index
backed by the given data.

The data slice must begin with either a
[table directory](https://learn.microsoft.com/en-us/typography/opentype/spec/otff#table-directory)
or a [ttc header](https://learn.microsoft.com/en-us/typography/opentype/spec/otff#ttc-header)
to be considered valid.

In other words, this accepts either font collection (ttc) or single
font (ttf/otf) files. If a single font file is provided, the index
parameter must be 0.

```rust
fn from_index(data: &'a [u8], index: u32) -> Result<Self, ReadError>
```



