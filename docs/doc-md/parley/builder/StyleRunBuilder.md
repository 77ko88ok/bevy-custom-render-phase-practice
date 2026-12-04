**parley > builder > StyleRunBuilder**

# Module: builder::StyleRunBuilder

## Contents

**Functions**

- [`push_style`](#push_style) - Adds a fully-specified style to the shared style table and
- [`push_style_run`](#push_style_run) - Adds a style run referencing an entry from the style table.

---

## parley::builder::StyleRunBuilder::push_style

*Function*

Adds a fully-specified style to the shared style table and
returns its index.

```rust
fn push_style<'family, 'settings>(self: & mut Self, style: TextStyle<'family, 'settings, B>) -> u16
```



## parley::builder::StyleRunBuilder::push_style_run

*Function*

Adds a style run referencing an entry from the style table.

Runs must be contiguous and non-overlapping, and must cover
`0..text.len()` once all runs have been added.

```rust
fn push_style_run<impl RangeBounds<usize>>(self: & mut Self, style_index: u16, range: impl Trait)
```



