**parley > editing > editor > PlainEditor**

# Module: editing::editor::PlainEditor

## Contents

**Functions**

- [`edit_styles`](#edit_styles) - Modify the styles provided for this editor.
- [`generation`](#generation) - Get the current `Generation` of the layout, to decide whether to draw.
- [`layout`](#layout) - Get the full read-only details from the layout, which will be updated if necessary.
- [`raw_text`](#raw_text) - Borrow the text content of the buffer, including the IME preedit
- [`refresh_layout`](#refresh_layout) - Update the layout if it is dirty.
- [`text`](#text) - Borrow the text content of the buffer.
- [`try_layout`](#try_layout) - Get the full read-only details from the layout, if valid.

---

## parley::editing::editor::PlainEditor::edit_styles

*Function*

Modify the styles provided for this editor.

```rust
fn edit_styles(self: & mut Self) -> & mut StyleSet<T>
```



## parley::editing::editor::PlainEditor::generation

*Function*

Get the current `Generation` of the layout, to decide whether to draw.

You should store the generation the editor was at when you last drew it, and then redraw
when the generation is different (`Generation` is [`PartialEq`], so supports the equality `==` operation).

```rust
fn generation(self: &Self) -> Generation
```



## parley::editing::editor::PlainEditor::layout

*Function*

Get the full read-only details from the layout, which will be updated if necessary.

If the required contexts are not available, then [`refresh_layout`](Self::refresh_layout) can
be called in a scope when they are available, and [`try_layout`](Self::try_layout) can
be used instead.

```rust
fn layout(self: & mut Self, font_cx: & mut FontContext, layout_cx: & mut LayoutContext<T>) -> &Layout<T>
```



## parley::editing::editor::PlainEditor::raw_text

*Function*

Borrow the text content of the buffer, including the IME preedit
region if any.

Application authors should generally prefer [`text`](Self::text). That method excludes the
IME preedit contents, which are not meaningful for applications to access; the
in-progress IME content is not itself what the user intends to write.

```rust
fn raw_text(self: &Self) -> &str
```



## parley::editing::editor::PlainEditor::refresh_layout

*Function*

Update the layout if it is dirty.

This should only be used alongside [`try_layout`](Self::try_layout)
or [`try_accessibility`](Self::try_accessibility), if those will be
called in a scope where the contexts are not available.

```rust
fn refresh_layout(self: & mut Self, font_cx: & mut FontContext, layout_cx: & mut LayoutContext<T>)
```



## parley::editing::editor::PlainEditor::text

*Function*

Borrow the text content of the buffer.

The return value is a `SplitString` because it
excludes the IME preedit region.

```rust
fn text(self: &Self) -> SplitString
```



## parley::editing::editor::PlainEditor::try_layout

*Function*

Get the full read-only details from the layout, if valid.

Returns `None` if the layout is not up-to-date.
You can call [`refresh_layout`](Self::refresh_layout) before using this method,
to ensure that the layout is up-to-date.

The [`layout`](Self::layout) method should generally be preferred.

```rust
fn try_layout(self: &Self) -> Option<&Layout<T>>
```



