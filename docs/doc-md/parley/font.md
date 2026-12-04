**parley > font**

# Module: font

## Contents

**Structs**

- [`FontContext`](#fontcontext) - A font database/cache (wrapper around a Fontique [`Collection`] and [`SourceCache`]).

---

## parley::font::FontContext

*Struct*

A font database/cache (wrapper around a Fontique [`Collection`] and [`SourceCache`]).

This type is designed to be a global resource with only one per-application (or per-thread).

**Fields:**
- `collection: fontique::Collection`
- `source_cache: fontique::SourceCache`

**Methods:**

- `fn new() -> Self` - Create a new `FontContext`, discovering system fonts if available.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



