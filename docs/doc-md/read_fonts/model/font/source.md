**read_fonts > model > font > source**

# Module: model::font::source

## Contents

**Enums**

- [`FontSource`](#fontsource) - Source for font data.

---

## read_fonts::model::font::source::FontSource

*Enum*

Source for font data.

**Variants:**
- `Blob(super::FontBlob)` - A nice flat buffer.
- `TableFunction(super::FontTableFunction)` - Lazy loader with per-table data provided by a function.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: T) -> Self`
- **From**
  - `fn from(value: Arc<dyn Fn>) -> Self`
- **From**
  - `fn from(value: FontTableFunction) -> Self`



