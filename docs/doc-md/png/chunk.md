**png > chunk**

# Module: chunk

## Contents

**Structs**

- [`ChunkType`](#chunktype)

**Functions**

- [`is_critical`](#is_critical) - Returns true if the chunk is critical.
- [`is_private`](#is_private) - Returns true if the chunk is private.
- [`reserved_set`](#reserved_set) - Checks whether the reserved bit of the chunk name is set.
- [`safe_to_copy`](#safe_to_copy) - Returns true if the chunk is safe to copy if unknown.

**Constants**

- [`IDAT`](#idat) - Image data
- [`IEND`](#iend) - Image trailer
- [`IHDR`](#ihdr) - Image header
- [`PLTE`](#plte) - Palette
- [`acTL`](#actl) - Animation control
- [`bKGD`](#bkgd) - Background colour
- [`cHRM`](#chrm) - Source system's pixel chromaticities
- [`cICP`](#cicp) - Coding-independent code points for video signal type identification chunk
- [`cLLI`](#clli) - Content Light Level Information chunk
- [`eXIf`](#exif) - EXIF metadata chunk
- [`fcTL`](#fctl) - Frame control
- [`fdAT`](#fdat) - Frame data
- [`gAMA`](#gama) - Source system's gamma value
- [`iCCP`](#iccp) - ICC profile chunk
- [`iTXt`](#itxt) - UTF-8 textual data
- [`mDCV`](#mdcv) - Mastering Display Color Volume chunk
- [`pHYs`](#phys) - Physical pixel dimensions
- [`sBIT`](#sbit)
- [`sRGB`](#srgb) - sRGB color space chunk
- [`tEXt`](#text) - Latin-1 uncompressed textual data
- [`tIME`](#time) - Image last-modification time
- [`tRNS`](#trns) - Transparency
- [`zTXt`](#ztxt) - Latin-1 compressed textual data

---

## png::chunk::ChunkType

*Struct*

**Tuple Struct**: `([u8; 4])`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## png::chunk::IDAT

*Constant*: `ChunkType`

Image data



## png::chunk::IEND

*Constant*: `ChunkType`

Image trailer



## png::chunk::IHDR

*Constant*: `ChunkType`

Image header



## png::chunk::PLTE

*Constant*: `ChunkType`

Palette



## png::chunk::acTL

*Constant*: `ChunkType`

Animation control



## png::chunk::bKGD

*Constant*: `ChunkType`

Background colour



## png::chunk::cHRM

*Constant*: `ChunkType`

Source system's pixel chromaticities



## png::chunk::cICP

*Constant*: `ChunkType`

Coding-independent code points for video signal type identification chunk



## png::chunk::cLLI

*Constant*: `ChunkType`

Content Light Level Information chunk



## png::chunk::eXIf

*Constant*: `ChunkType`

EXIF metadata chunk



## png::chunk::fcTL

*Constant*: `ChunkType`

Frame control



## png::chunk::fdAT

*Constant*: `ChunkType`

Frame data



## png::chunk::gAMA

*Constant*: `ChunkType`

Source system's gamma value



## png::chunk::iCCP

*Constant*: `ChunkType`

ICC profile chunk



## png::chunk::iTXt

*Constant*: `ChunkType`

UTF-8 textual data



## png::chunk::is_critical

*Function*

Returns true if the chunk is critical.

```rust
fn is_critical(ChunkType: ChunkType) -> bool
```



## png::chunk::is_private

*Function*

Returns true if the chunk is private.

```rust
fn is_private(ChunkType: ChunkType) -> bool
```



## png::chunk::mDCV

*Constant*: `ChunkType`

Mastering Display Color Volume chunk



## png::chunk::pHYs

*Constant*: `ChunkType`

Physical pixel dimensions



## png::chunk::reserved_set

*Function*

Checks whether the reserved bit of the chunk name is set.
If it is set the chunk name is invalid.

```rust
fn reserved_set(ChunkType: ChunkType) -> bool
```



## png::chunk::sBIT

*Constant*: `ChunkType`



## png::chunk::sRGB

*Constant*: `ChunkType`

sRGB color space chunk



## png::chunk::safe_to_copy

*Function*

Returns true if the chunk is safe to copy if unknown.

```rust
fn safe_to_copy(ChunkType: ChunkType) -> bool
```



## png::chunk::tEXt

*Constant*: `ChunkType`

Latin-1 uncompressed textual data



## png::chunk::tIME

*Constant*: `ChunkType`

Image last-modification time



## png::chunk::tRNS

*Constant*: `ChunkType`

Transparency



## png::chunk::zTXt

*Constant*: `ChunkType`

Latin-1 compressed textual data



