**gltf_json > path**

# Module: path

## Contents

**Structs**

- [`Path`](#path) - An immutable JSON source path.

---

## gltf_json::path::Path

*Struct*

An immutable JSON source path.

**Tuple Struct**: `(String)`

**Methods:**

- `fn new() -> Self` - Creates an empty JSON source path.
- `fn field(self: &Self, name: &str) -> Self` - Returns a new path ending with the given field.
- `fn index(self: &Self, index: usize) -> Self` - Returns a new path ending with the given array index.
- `fn key(self: &Self, key: &str) -> Self` - Returns a new path ending with the given object key.
- `fn value_str(self: &Self, value: &str) -> Self` - Provides a string value for a JSON path.
- `fn as_str(self: &Self) -> &str` - Returns a view into the internal representation.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



