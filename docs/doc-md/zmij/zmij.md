**zmij**

# Module: zmij

## Contents

**Structs**

- [`Buffer`](#buffer) - Safe API for formatting floating point numbers to text.

**Traits**

- [`Float`](#float) - A floating point number, f32 or f64, that can be written into a

---

## zmij::Buffer

*Struct*

Safe API for formatting floating point numbers to text.

## Example

```
let mut buffer = zmij::Buffer::new();
let printed = buffer.format_finite(1.234);
assert_eq!(printed, "1.234");
```

**Methods:**

- `fn new() -> Self` - This is a cheap operation; you don't need to worry about reusing buffers
- `fn format<F>(self: & mut Self, f: F) -> &str` - Print a floating point number into this buffer and return a reference to
- `fn format_finite<F>(self: & mut Self, f: F) -> &str` - Print a floating point number into this buffer and return a reference to

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## zmij::Float

*Trait*

A floating point number, f32 or f64, that can be written into a
[`zmij::Buffer`][Buffer].

This trait is sealed and cannot be implemented for types outside of the
`zmij` crate.



