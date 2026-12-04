**derive_more > as**

# Module: as

## Contents

**Structs**

- [`Conv`](#conv) - Container to specialize over.

**Traits**

- [`ExtractRef`](#extractref) - Trait performing the specialization.

---

## derive_more::as::Conv

*Struct*

Container to specialize over.

**Generic Parameters:**
- Frm
- To

**Tuple Struct**: `()`

**Trait Implementations:**

- **ExtractRef**
  - `fn __extract_ref(self: &Self, frm: <Self as >::Frm) -> <Self as >::To`
- **ExtractRef**
  - `fn __extract_ref(self: &Self, frm: <Self as >::Frm) -> <Self as >::To`
- **Default**
  - `fn default() -> Self`



## derive_more::as::ExtractRef

*Trait*

Trait performing the specialization.

**Methods:**

- `Frm`: Input reference type.
- `To`: Output reference type.
- `__extract_ref`: Extracts the output type from the input one.



