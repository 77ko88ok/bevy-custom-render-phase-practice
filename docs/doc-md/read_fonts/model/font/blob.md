**read_fonts > model > font > blob**

# Module: model::font::blob

## Contents

**Enums**

- [`FontBlob`](#fontblob) - Font data as a blob of bytes.

---

## read_fonts::model::font::blob::FontBlob

*Enum*

Font data as a blob of bytes.

**Variants:**
- `Static(&'static [u8])` - A borrowed static reference to a slice of bytes.
- `Shared(alloc::sync::Arc<dyn AsRef>)` - An `Arc` containing anything that can be viewed as a contiguous slice

**Trait Implementations:**

- **From**
  - `fn from(value: Vec<u8>) -> Self`
- **From**
  - `fn from(value: &'static [u8]) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: Arc<dyn AsRef>) -> Self`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[u8]`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



