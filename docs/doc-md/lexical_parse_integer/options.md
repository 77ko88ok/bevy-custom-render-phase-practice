**lexical_parse_integer > options**

# Module: options

## Contents

**Structs**

- [`Options`](#options) - Options to customize the parsing integers.
- [`OptionsBuilder`](#optionsbuilder) - Builder for [`Options`].

**Constants**

- [`LARGE_NUMBERS`](#large_numbers) - Options optimized for large numbers and long strings.
- [`SMALL_NUMBERS`](#small_numbers) - Options optimized for small numbers.
- [`STANDARD`](#standard) - Standard number format.

---

## lexical_parse_integer::options::LARGE_NUMBERS

*Constant*: `Options`

Options optimized for large numbers and long strings.



## lexical_parse_integer::options::Options

*Struct*

Options to customize the parsing integers.

# Examples

```rust
use lexical_parse_integer::{FromLexicalWithOptions, Options};
use lexical_parse_integer::format::STANDARD;

const OPTIONS: Options = Options::builder()
    .no_multi_digit(true)
    .build_strict();

let value = "1234";
let result = u64::from_lexical_with_options::<STANDARD>(value.as_bytes(), &OPTIONS);
assert_eq!(result, Ok(1234));
```

**Methods:**

- `fn new() -> Self` - Create [`Options`] with default values.
- `fn from_radix(_: u8) -> Self` - Create the default options for a given radix.
- `fn is_valid(self: &Self) -> bool` - Check if the builder state is valid (always [`true`]).
- `fn get_no_multi_digit(self: &Self) -> bool` - Get if we disable the use of multi-digit optimizations.
- `fn no_multi_digit(self: & mut Self, no_multi_digit: bool)` - Set if we disable the use of multi-digit optimizations.
- `fn set_no_multi_digit(self: & mut Self, no_multi_digit: bool)` - Set if we disable the use of multi-digit optimizations.
- `fn builder() -> OptionsBuilder` - Get [`OptionsBuilder`] as a static function.
- `fn rebuild(self: &Self) -> OptionsBuilder` - Create [`OptionsBuilder`] using existing values.

**Traits:** Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ParseOptions**
  - `fn is_valid(self: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## lexical_parse_integer::options::OptionsBuilder

*Struct*

Builder for [`Options`].

# Examples

```rust
use lexical_parse_integer::{FromLexicalWithOptions, Options};
use lexical_parse_integer::format::STANDARD;

const OPTIONS: Options = Options::builder()
    .no_multi_digit(true)
    .build_strict();

let value = "1234";
let result = u64::from_lexical_with_options::<STANDARD>(value.as_bytes(), &OPTIONS);
assert_eq!(result, Ok(1234));
```

**Methods:**

- `fn new() -> Self` - Create new options builder with default options.
- `fn get_no_multi_digit(self: &Self) -> bool` - Get if we disable the use of multi-digit optimizations.
- `fn no_multi_digit(self: Self, no_multi_digit: bool) -> Self` - Set if we disable the use of multi-digit optimizations.
- `fn is_valid(self: &Self) -> bool` - Check if the builder state is valid (always [`true`]).
- `fn build_unchecked(self: &Self) -> Options` - Build the [`Options`] struct without validation.
- `fn build_strict(self: &Self) -> Options` - Build the [`Options`] struct.
- `fn build(self: &Self) -> Result<Options>` - Build the [`Options`] struct. Always [`Ok`].

**Traits:** Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## lexical_parse_integer::options::SMALL_NUMBERS

*Constant*: `Options`

Options optimized for small numbers.



## lexical_parse_integer::options::STANDARD

*Constant*: `Options`

Standard number format.



