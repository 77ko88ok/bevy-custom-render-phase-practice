**font_types > table_data**

# Module: table_data

## Contents

**Structs**

- [`TableDataRef`](#tabledataref) - The bytes of a table whose start holds a header of type `H`.

---

## font_types::table_data::TableDataRef

*Struct*

The bytes of a table whose start holds a header of type `H`.

The length is checked once, when the reference is made, so reading the
header's fields needs no further bounds checks.

**Generic Parameters:**
- 'a
- H

**Methods:**

- `fn new(data: &'a [u8]) -> Option<Self>` - Creates a reference to the given data, or `None` if it is too short to
- `fn header(self: &Self) -> &'a H` - Returns the header at the start of the data.
- `fn data(self: &Self) -> &'a [u8]` - Returns all of the data, including the header.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



