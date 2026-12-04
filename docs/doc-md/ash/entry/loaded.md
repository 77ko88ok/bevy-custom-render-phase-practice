**ash > entry > loaded**

# Module: entry::loaded

## Contents

**Enums**

- [`LoadingError`](#loadingerror)

---

## ash::entry::loaded::LoadingError

*Enum*

**Variants:**
- `LibraryLoadFailure(libloading::Error)`
- `MissingEntryPoint(MissingEntryPoint)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Error**
  - `fn source(self: &Self) -> Option<&dyn std::error::Error>`



