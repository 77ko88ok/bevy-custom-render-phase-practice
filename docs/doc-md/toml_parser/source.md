**toml_parser > source**

# Module: source

## Contents

**Structs**

- [`Raw`](#raw) - A slice of [`Source`]
- [`Source`](#source) - Data encoded as TOML
- [`Span`](#span) - Location within the [`Source`]

**Traits**

- [`SourceIndex`](#sourceindex) - A helper trait used for indexing operations on [`Source`]

---

## toml_parser::source::Raw

*Struct*

A slice of [`Source`]

**Generic Parameters:**
- 'i

**Methods:**

- `fn new_unchecked(raw: &'i str, encoding: Option<Encoding>, span: Span) -> Self`
- `fn decode_key(self: &Self, output: & mut dyn StringBuilder, error: & mut dyn ErrorSink)`
- `fn decode_scalar(self: &Self, output: & mut dyn StringBuilder, error: & mut dyn ErrorSink) -> crate::decoder::scalar::ScalarKind`
- `fn decode_whitespace(self: &Self, _error: & mut dyn ErrorSink)`
- `fn decode_comment(self: &Self, error: & mut dyn ErrorSink)`
- `fn decode_newline(self: &Self, error: & mut dyn ErrorSink)`
- `fn as_str(self: &Self) -> &'i str`
- `fn as_bytes(self: &Self) -> &'i [u8]`
- `fn len(self: &Self) -> usize`
- `fn is_empty(self: &Self) -> bool`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## toml_parser::source::Source

*Struct*

Data encoded as TOML

**Generic Parameters:**
- 'i

**Methods:**

- `fn new(input: &'i str) -> Self`
- `fn lex(self: &Self) -> Lexer<'i>` - Start lexing the TOML encoded data
- `fn input(self: &Self) -> &'i str` - Access the TOML encoded `&str`
- `fn get<impl SourceIndex>(self: &Self, span: impl Trait) -> Option<Raw<'i>>` - Return a subslice of the input

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## toml_parser::source::SourceIndex

*Trait*

A helper trait used for indexing operations on [`Source`]

**Methods:**

- `get`: Return a subslice of the input



## toml_parser::source::Span

*Struct*

Location within the [`Source`]

**Methods:**

- `fn new_unchecked(start: usize, end: usize) -> Self`
- `fn is_empty(self: &Self) -> bool`
- `fn len(self: &Self) -> usize`
- `fn start(self: &Self) -> usize`
- `fn end(self: &Self) -> usize`
- `fn before(self: &Self) -> Self`
- `fn after(self: &Self) -> Self`
- `fn append(self: &Self, after: Self) -> Self` - Extend this `Raw` to the end of `after`

**Traits:** Eq, Copy

**Trait Implementations:**

- **SourceIndex**
  - `fn get<'i>(self: Self, source: &Source<'i>) -> Option<Raw<'i>>`
- **Add**
  - `fn add(self: Self, offset: usize) -> <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: usize)`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



