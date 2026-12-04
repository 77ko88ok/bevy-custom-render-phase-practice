**parley > editing > editor > PlainEditorDriver**

# Module: editing::editor::PlainEditorDriver

## Contents

**Functions**

- [`clear_compose`](#clear_compose) - Stop IME composing.
- [`finish_compose`](#finish_compose) - Commit the IME preedit text, if any.
- [`select_hard_line_at_point`](#select_hard_line_at_point) - Select the "logical" line at the point.

---

## parley::editing::editor::PlainEditorDriver::clear_compose

*Function*

Stop IME composing.

This removes the IME preedit text, shows the cursor if it was hidden,
and moves the cursor to the start of the former preedit region.

```rust
fn clear_compose(self: & mut Self)
```



## parley::editing::editor::PlainEditorDriver::finish_compose

*Function*

Commit the IME preedit text, if any.

This doesn't change the selection, but shows the cursor if
it was hidden.

```rust
fn finish_compose(self: & mut Self)
```



## parley::editing::editor::PlainEditorDriver::select_hard_line_at_point

*Function*

Select the "logical" line at the point.

The logical line is defined by line break characters, such as `\n`, rather than due to soft-wrapping.

```rust
fn select_hard_line_at_point(self: & mut Self, x: f32, y: f32)
```



