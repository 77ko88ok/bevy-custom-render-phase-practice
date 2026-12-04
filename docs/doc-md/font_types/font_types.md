**font_types**

# Module: font_types

## Contents

**Macros**

- [`newtype_scalar`](#newtype_scalar) - An internal macro for implementing the `RawType` trait.

**Constants**

- [`CFF_SFNT_VERSION`](#cff_sfnt_version) - The SFNT version for fonts containing CFF outlines.
- [`TRUE_SFNT_VERSION`](#true_sfnt_version) - The SFNT version for legacy Apple fonts containing TrueType outlines.
- [`TTC_HEADER_TAG`](#ttc_header_tag) - The header tag for a font collection file.
- [`TT_SFNT_VERSION`](#tt_sfnt_version) - The SFNT version for fonts containing TrueType outlines.

---

## font_types::CFF_SFNT_VERSION

*Constant*: `u32`

The SFNT version for fonts containing CFF outlines.



## font_types::TRUE_SFNT_VERSION

*Constant*: `u32`

The SFNT version for legacy Apple fonts containing TrueType outlines.



## font_types::TTC_HEADER_TAG

*Constant*: `Tag`

The header tag for a font collection file.



## font_types::TT_SFNT_VERSION

*Constant*: `u32`

The SFNT version for fonts containing TrueType outlines.



## font_types::newtype_scalar

*Declarative Macro*

An internal macro for implementing the `RawType` trait.

```rust
macro_rules! newtype_scalar {
    ($ty:ident, $raw:ty) => { ... };
}
```



