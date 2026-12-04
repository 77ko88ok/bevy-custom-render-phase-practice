**read_fonts > ps > cff > font > CffFontRef**

# Module: ps::cff::font::CffFontRef

## Contents

**Functions**

- [`subfont`](#subfont) - Returns the subfont with the given index and normalized variation
- [`subfont_hinted`](#subfont_hinted) - Returns the subfont and hinting parameters for the given index and
- [`subfont_index`](#subfont_index) - Returns the subfont index for the given glyph.

---

## read_fonts::ps::cff::font::CffFontRef::subfont

*Function*

Returns the subfont with the given index and normalized variation
coordinates.

```rust
fn subfont(self: &Self, index: u16, coords: &[F2Dot14]) -> Result<Subfont, Error>
```



## read_fonts::ps::cff::font::CffFontRef::subfont_hinted

*Function*

Returns the subfont and hinting parameters for the given index and
normalized variation coordinates.

```rust
fn subfont_hinted(self: &Self, index: u16, coords: &[F2Dot14]) -> Result<(Subfont, HintingParams), Error>
```



## read_fonts::ps::cff::font::CffFontRef::subfont_index

*Function*

Returns the subfont index for the given glyph.

```rust
fn subfont_index(self: &Self, gid: GlyphId) -> Option<u16>
```



