**parlance > script**

# Module: script

## Contents

**Structs**

- [`Script`](#script) - An ISO 15924 script identifier (four ASCII letters).

**Enums**

- [`ParseScriptError`](#parsescripterror) - An error returned from parsing a [`Script`].

---

## parlance::script::ParseScriptError

*Enum*

An error returned from parsing a [`Script`].

**Variants:**
- `InvalidLength` - The input was not exactly four bytes.
- `InvalidBytes` - The input contained non-ASCII alphabetic bytes.

**Traits:** Eq, Error, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## parlance::script::Script

*Struct*

An ISO 15924 script identifier (four ASCII letters).

This type stores the canonical `Titlecase` form (e.g. `Latn`, `Cyrl`).

**Methods:**

- `fn from_bytes(raw: [u8; 4]) -> Self` - Creates a `Script` from raw ISO 15924 bytes.
- `fn from_str_unchecked(s: &str) -> Self` - Creates a `Script` from a 4-byte string literal.
- `fn to_bytes(self: Self) -> [u8; 4]` - Returns the raw ISO 15924 bytes.
- `fn as_str(self: &Self) -> &str` - Returns the canonical string form (e.g. `Latn`).
- `fn parse(s: &str) -> Result<Self, ParseScriptError>` - Parses an ISO 15924 script identifier.
- `fn is_cursive(self: Self) -> bool` - Whether this is a cursive script according to [CSS Text 3 Appendix D][css-cursive-scripts].

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`



