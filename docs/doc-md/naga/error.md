**naga > error**

# Module: error

## Contents

**Structs**

- [`ShaderError`](#shadererror)

---

## naga::error::ShaderError

*Struct*

**Generic Parameters:**
- E

**Fields:**
- `source: alloc::string::String` - The source code of the shader.
- `label: Option<alloc::string::String>`
- `inner: alloc::boxed::Box<E>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Error**
  - `fn source(self: &Self) -> Option<&dyn Error>`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



