**libloading > safe**

# Module: safe

## Contents

**Structs**

- [`Library`](#library) - A loaded dynamic library.
- [`Symbol`](#symbol) - Symbol from a library.

---

## libloading::safe::Library

*Struct*

A loaded dynamic library.

**Tuple Struct**: `()`

**Methods:**

- `fn new<P>(filename: P) -> Result<Library, Error>` - Find and load a dynamic library.
- `fn get<T>(self: &Self, symbol: &[u8]) -> Result<Symbol<T>, Error>` - Get a pointer to a function or static variable by symbol name.
- `fn close(self: Self) -> Result<(), Error>` - Unload the library.

**Traits:** Sync, Send

**Trait Implementations:**

- **From**
  - `fn from(lib: imp::Library) -> Library`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## libloading::safe::Symbol

*Struct*

Symbol from a library.

This type is a safeguard against using dynamically loaded symbols after a `Library` is
unloaded. The primary method to create an instance of a `Symbol` is via [`Library::get`].

The `Deref` trait implementation allows the use of `Symbol` as if it was a function or variable
itself, without taking care to “extract” the function or variable manually most of the time.

[`Library::get`]: Library::get

**Generic Parameters:**
- 'lib
- T

**Methods:**

- `fn lift_option(self: Self) -> Option<Symbol<'lib, T>>` - Lift Option out of the symbol.
- `fn into_raw(self: Self) -> imp::Symbol<T>` - Extract the wrapped `os::platform::Symbol`.
- `fn from_raw<L>(sym: imp::Symbol<T>, library: &'lib L) -> Symbol<'lib, T>` - Wrap the `os::platform::Symbol` into this safe wrapper.
- `fn try_as_raw_ptr(self: Self) -> Option<*mut raw::c_void>` - Try to convert the symbol into a raw pointer.

**Traits:** Sync, Send

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &T`
- **Clone**
  - `fn clone(self: &Self) -> Symbol<'lib, T>`



