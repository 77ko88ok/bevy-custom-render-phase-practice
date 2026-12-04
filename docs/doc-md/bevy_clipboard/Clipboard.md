**bevy_clipboard > Clipboard**

# Module: Clipboard

## Contents

**Functions**

- [`fetch_text`](#fetch_text) - Fetches UTF-8 text from the clipboard and returns it via a `ClipboardRead`.
- [`set_text`](#set_text) - Places the text onto the clipboard. Any valid UTF-8 string is accepted.

---

## bevy_clipboard::Clipboard::fetch_text

*Function*

Fetches UTF-8 text from the clipboard and returns it via a `ClipboardRead`.

On Windows and Unix `ClipboardRead`s are completed instantly, on wasm32 the result is fetched asynchronously.

```rust
fn fetch_text(self: & mut Self) -> ClipboardRead
```



## bevy_clipboard::Clipboard::set_text

*Function*

Places the text onto the clipboard. Any valid UTF-8 string is accepted.

# Errors

Returns error if `text` failed to be stored on the clipboard.

```rust
fn set_text<'a, T>(self: & mut Self, text: T) -> Result<(), ClipboardError>
```



