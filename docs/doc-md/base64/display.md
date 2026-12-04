**base64 > display**

# Module: display

## Contents

**Structs**

- [`Base64Display`](#base64display) - A convenience wrapper for base64'ing bytes into a format string without heap allocation.

---

## base64::display::Base64Display

*Struct*

A convenience wrapper for base64'ing bytes into a format string without heap allocation.

**Generic Parameters:**
- 'a
- 'e
- E

**Methods:**

- `fn new(bytes: &'a [u8], engine: &'e E) -> Base64Display<'a, 'e, E>` - Create a `Base64Display` with the provided engine.

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, formatter: & mut Formatter) -> Result<(), fmt::Error>`



