**parley > layout > layout > Layout**

# Module: layout::layout::Layout

## Contents

**Functions**

- [`align`](#align) - Apply alignment to the layout.
- [`break_all_lines`](#break_all_lines) - Breaks all lines with the specified maximum advance.
- [`break_lines`](#break_lines) - Returns line breaker to compute lines for the layout.
- [`len`](#len) - Returns the number of lines in the layout.

---

## parley::layout::layout::Layout::align

*Function*

Apply alignment to the layout.

You must perform line breaking prior to aligning, through [`Layout::break_lines`] or
[`Layout::break_all_lines`].

If a finite `max_advance` is supplied to `Layout::break_all_lines` then that width will be applied
relative to that width. Otherwise alignment will be applied relative to the width of the
longest line as computed by line breaking.

If line-specific `offset` and `max_advance` are set using the advanced methods on the `BreakLines`
struct then each line will be aligned individually within its line box.

```rust
fn align(self: & mut Self, alignment: Alignment, options: AlignmentOptions)
```



## parley::layout::layout::Layout::break_all_lines

*Function*

Breaks all lines with the specified maximum advance.

```rust
fn break_all_lines(self: & mut Self, max_advance: Option<f32>)
```



## parley::layout::layout::Layout::break_lines

*Function*

Returns line breaker to compute lines for the layout.

```rust
fn break_lines(self: & mut Self) -> BreakLines<B>
```



## parley::layout::layout::Layout::len

*Function*

Returns the number of lines in the layout.

```rust
fn len(self: &Self) -> usize
```



