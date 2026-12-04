**lexical_write_integer > options**

# Module: options

## Contents

**Structs**

- [`Options`](#options) - Immutable options to customize writing integers.
- [`OptionsBuilder`](#optionsbuilder) - Builder for [`Options`].

**Constants**

- [`STANDARD`](#standard) - Standard number format.

---

## lexical_write_integer::options::Options

*Struct*

Immutable options to customize writing integers.

# Examples

```rust
use core::str;

use lexical_write_integer::{Options, ToLexicalWithOptions};
use lexical_write_integer::format::STANDARD;

const OPTIONS: Options = Options::builder()
    .build_strict();

const BUFFER_SIZE: usize = OPTIONS.buffer_size_const::<u64, STANDARD>();
let mut buffer = [0u8; BUFFER_SIZE];
let value = 1234u64;
let digits = value.to_lexical_with_options::<STANDARD>(&mut buffer, &OPTIONS);
assert_eq!(str::from_utf8(digits), Ok("1234"));
```

**Methods:**

- `fn new() -> Self` - Create options with default values.
- `fn from_radix(_: u8) -> Self` - Create the default options for a given radix.
- `fn is_valid(self: &Self) -> bool` - Check if the options state is valid.
- `fn buffer_size_const<T, const FORMAT>(self: &Self) -> usize` - Get an upper bound on the required buffer size.
- `fn builder() -> OptionsBuilder` - Get [`OptionsBuilder`] as a static function.
- `fn rebuild(self: &Self) -> OptionsBuilder` - Create [`OptionsBuilder`] using existing values.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **WriteOptions**
  - `fn is_valid(self: &Self) -> bool`
  - `fn buffer_size<T, const FORMAT>(self: &Self) -> usize` - Get an upper bound on the required buffer size.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## lexical_write_integer::options::OptionsBuilder

*Struct*

Builder for [`Options`].

# Examples

```rust
use core::str;

use lexical_write_integer::{Options, ToLexicalWithOptions};
use lexical_write_integer::format::STANDARD;

const OPTIONS: Options = Options::builder()
    .build_strict();

const BUFFER_SIZE: usize = OPTIONS.buffer_size_const::<u64, STANDARD>();
let mut buffer = [0u8; BUFFER_SIZE];
let value = 1234u64;
let digits = value.to_lexical_with_options::<STANDARD>(&mut buffer, &OPTIONS);
assert_eq!(str::from_utf8(digits), Ok("1234"));
```

**Methods:**

- `fn new() -> Self` - Create new options builder with default options.
- `fn is_valid(self: &Self) -> bool` - Check if the builder state is valid.
- `fn build_unchecked(self: &Self) -> Options` - Build the [`Options`] struct without validation.
- `fn build_strict(self: &Self) -> Options` - Build the [`Options`] struct.
- `fn build(self: &Self) -> Result<Options>` - Build the [`Options`] struct.

**Traits:** Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## lexical_write_integer::options::STANDARD

*Constant*: `Options`

Standard number format.



