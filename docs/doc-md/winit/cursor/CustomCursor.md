**winit > cursor > CustomCursor**

# Module: cursor::CustomCursor

## Contents

**Functions**

- [`from_rgba`](#from_rgba) - Creates a new cursor from an rgba buffer.

---

## winit::cursor::CustomCursor::from_rgba

*Function*

Creates a new cursor from an rgba buffer.

The alpha channel is assumed to be **not** premultiplied.

```rust
fn from_rgba<impl Into<Vec<u8>>>(rgba: impl Trait, width: u16, height: u16, hotspot_x: u16, hotspot_y: u16) -> Result<CustomCursorSource, BadImage>
```



