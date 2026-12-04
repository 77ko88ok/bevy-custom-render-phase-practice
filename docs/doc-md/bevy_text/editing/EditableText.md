**bevy_text > editing > EditableText**

# Module: editing::EditableText

## Contents

**Functions**

- [`apply_pending_edits`](#apply_pending_edits) - Applies all [`TextEdit`]s in `pending_edits` immediately, updating the [`PlainEditor`] text / cursor state accordingly.
- [`queue_edit`](#queue_edit) - Queue a [`TextEdit`] action to be applied later by the [`apply_text_edits`] system.
- [`value`](#value) - Get the current text input as a [`SplitString`].

---

## bevy_text::editing::EditableText::apply_pending_edits

*Function*

Applies all [`TextEdit`]s in `pending_edits` immediately, updating the [`PlainEditor`] text / cursor state accordingly.

[`FontContext`] should be gathered from the [`FontCx`] resource, and [`LayoutContext`] should be gathered from the [`LayoutCx`] resource.

On platforms with async clipboard reads (wasm32), a [`TextEdit::Paste`] whose
contents aren't yet available acts as a barrier: this call parks the in-flight
read on [`EditableText`] and leaves the remaining edits queued in order. Each
subsequent frame re-polls the read, and processing resumes once it resolves.
On native targets clipboard reads are synchronous, so this barrier collapses.

```rust
fn apply_pending_edits<impl Fn(char) -> bool>(self: & mut Self, font_context: & mut FontContext, layout_context: & mut LayoutContext<TextBrush>, clipboard: & mut bevy_clipboard::Clipboard, char_filter: impl Trait)
```



## bevy_text::editing::EditableText::queue_edit

*Function*

Queue a [`TextEdit`] action to be applied later by the [`apply_text_edits`] system.

```rust
fn queue_edit(self: & mut Self, edit: TextEdit)
```



## bevy_text::editing::EditableText::value

*Function*

Get the current text input as a [`SplitString`].

A [`SplitString`] can be converted into a [`String`] using `to_string` if needed.

```rust
fn value(self: &Self) -> SplitString
```



