**bevy_clipboard > ClipboardRead**

# Module: ClipboardRead

## Contents

**Functions**

- [`poll_result`](#poll_result) - The result of an attempt to read from the clipboard, once ready.

---

## bevy_clipboard::ClipboardRead::poll_result

*Function*

The result of an attempt to read from the clipboard, once ready.

Returns `None` if the result is still pending or has already been taken.

```rust
fn poll_result(self: & mut Self) -> Option<Result<T, ClipboardError>>
```



