**skrifa > outline > DrawSettings**

# Module: outline::DrawSettings

## Contents

**Functions**

- [`hinted`](#hinted) - Creates settings for a hinted draw operation using hinting data
- [`unhinted`](#unhinted) - Creates settings for an unhinted draw operation with the given size and
- [`with_memory`](#with_memory) - Builder method to associate a user memory buffer to be used for

---

## skrifa::outline::DrawSettings::hinted

*Function*

Creates settings for a hinted draw operation using hinting data
contained in the font.

If `is_pedantic` is true then any error that occurs during hinting will
cause drawing to fail. This is equivalent to the `FT_LOAD_PEDANTIC` flag
in FreeType.

The font size, location in variation space and hinting mode are
defined by the current configuration of the given hinting instance.

```rust
fn hinted(instance: &'a HintingInstance, is_pedantic: bool) -> Self
```



## skrifa::outline::DrawSettings::unhinted

*Function*

Creates settings for an unhinted draw operation with the given size and
location in variation space.

```rust
fn unhinted<impl Into<LocationRef<'a>>>(size: Size, location: impl Trait) -> Self
```



## skrifa::outline::DrawSettings::with_memory

*Function*

Builder method to associate a user memory buffer to be used for
temporary allocations during drawing.

The required size of this buffer can be computed using the
[`OutlineGlyph::draw_memory_size`] method.

If not provided, any necessary memory will be allocated internally.

```rust
fn with_memory(self: Self, memory: Option<&'a  mut [u8]>) -> Self
```



