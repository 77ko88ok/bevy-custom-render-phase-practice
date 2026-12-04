**winit > icon > Icon**

# Module: icon::Icon

## Contents

**Functions**

- [`from_rgba`](#from_rgba) - Creates an icon from 32bpp RGBA data.

---

## winit::icon::Icon::from_rgba

*Function*

Creates an icon from 32bpp RGBA data.

The length of `rgba` must be divisible by 4, and `width * height` must equal
`rgba.len() / 4`. Otherwise, this will return a `BadIcon` error.

```rust
fn from_rgba(rgba: Vec<u8>, width: u32, height: u32) -> Result<Self, BadIcon>
```



