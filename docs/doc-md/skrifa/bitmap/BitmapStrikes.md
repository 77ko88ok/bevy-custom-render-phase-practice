**skrifa > bitmap > BitmapStrikes**

# Module: bitmap::BitmapStrikes

## Contents

**Functions**

- [`with_format`](#with_format) - Creates a new `BitmapStrikes` for the given font and format.

---

## skrifa::bitmap::BitmapStrikes::with_format

*Function*

Creates a new `BitmapStrikes` for the given font and format.

Returns `None` if the requested format is not available.

```rust
fn with_format(font: &FontRef<'a>, format: BitmapFormat) -> Option<Self>
```



