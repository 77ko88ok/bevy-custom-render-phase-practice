**windows_core > agile_reference**

# Module: agile_reference

## Contents

**Structs**

- [`AgileReference`](#agilereference) - A type representing an agile reference to a COM/WinRT object.

---

## windows_core::agile_reference::AgileReference

*Struct*

A type representing an agile reference to a COM/WinRT object.

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn new(object: &T) -> Result<Self>` - Creates an agile reference to the object.
- `fn resolve(self: &Self) -> Result<T>` - Retrieves a proxy to the target of the `AgileReference` object that may safely be used within any thread context in which get is called.

**Traits:** Sync, Send, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



