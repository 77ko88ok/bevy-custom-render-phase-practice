**matchers**

# Module: matchers

## Contents

**Structs**

- [`Matcher`](#matcher) - A reference to a [`Pattern`] that matches a single input.
- [`Pattern`](#pattern) - A compiled match pattern that can match multipe inputs, or return a

---

## matchers::Matcher

*Struct*

A reference to a [`Pattern`] that matches a single input.

[`Pattern`]: ../struct.Pattern.html

**Generic Parameters:**
- A

**Methods:**

- `fn is_matched(self: &Self) -> bool` - Returns `true` if this `Matcher` has matched any input that has been
- `fn matches<impl AsRef<str>>(self: Self, s: &impl Trait) -> bool` - Returns `true` if this pattern matches the formatted output of the given
- `fn debug_matches<impl fmt::Debug>(self: Self, d: &impl Trait) -> bool` - Returns `true` if this pattern matches the formatted output of the given
- `fn display_matches<impl fmt::Display>(self: Self, d: &impl Trait) -> bool` - Returns `true` if this pattern matches the formatted output of the given
- `fn read_matches<impl io::Read + Sized>(self: Self, io: impl Trait) -> io::Result<bool>` - Returns either a `bool` indicating whether or not this pattern matches the

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Write**
  - `fn write_str(self: & mut Self, s: &str) -> fmt::Result`
- **Write**
  - `fn write(self: & mut Self, bytes: &[u8]) -> Result<usize, io::Error>`
  - `fn flush(self: & mut Self) -> Result<(), io::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## matchers::Pattern

*Struct*

A compiled match pattern that can match multipe inputs, or return a
[`Matcher`] that matches a single input.

[`Matcher`]: ../struct.Matcher.html

**Generic Parameters:**
- A

**Methods:**

- `fn new(pattern: &str) -> Result<Self, BuildError>` - Returns a new `Pattern` for the given regex, or an error if the regex
- `fn new_anchored(pattern: &str) -> Result<Self, BuildError>` - Returns a new `Pattern` anchored at the beginning of the input stream,
- `fn matcher(self: &Self) -> Matcher<&A>` - Obtains a `matcher` for this pattern.
- `fn matches<impl AsRef<str>>(self: &Self, s: &impl Trait) -> bool` - Returns `true` if this pattern matches the given string.
- `fn debug_matches<impl fmt::Debug>(self: &Self, d: &impl Trait) -> bool` - Returns `true` if this pattern matches the formatted output of the given
- `fn display_matches<impl fmt::Display>(self: &Self, d: &impl Trait) -> bool` - Returns `true` if this pattern matches the formatted output of the given
- `fn read_matches<impl io::Read>(self: &Self, io: impl Trait) -> io::Result<bool>` - Returns either a `bool` indicating whether or not this pattern matches the

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`



