**itertools > format**

# Module: format

## Contents

**Structs**

- [`Format`](#format) - Format all iterator elements lazily, separated by `sep`.
- [`FormatWith`](#formatwith) - Format all iterator elements lazily, separated by `sep`.

---

## itertools::format::Format

*Struct*

Format all iterator elements lazily, separated by `sep`.

The format value can only be formatted once, after that the iterator is
exhausted.

See [`.format()`](crate::Itertools::format)
for more information.

**Generic Parameters:**
- 'a
- I

**Trait Implementations:**

- **UpperExp**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **LowerExp**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Octal**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Binary**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Pointer**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## itertools::format::FormatWith

*Struct*

Format all iterator elements lazily, separated by `sep`.

The format value can only be formatted once, after that the iterator is
exhausted.

See [`.format_with()`](crate::Itertools::format_with) for more information.

**Generic Parameters:**
- 'a
- I
- F

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



