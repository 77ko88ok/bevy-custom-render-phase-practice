**toml_parser > lexer > token**

# Module: lexer::token

## Contents

**Structs**

- [`Token`](#token) - An unvalidated TOML Token

**Enums**

- [`TokenKind`](#tokenkind)

---

## toml_parser::lexer::token::Token

*Struct*

An unvalidated TOML Token

**Methods:**

- `fn kind(self: &Self) -> TokenKind`
- `fn span(self: &Self) -> Span`

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **SourceIndex**
  - `fn get<'i>(self: Self, source: &Source<'i>) -> Option<Raw<'i>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## toml_parser::lexer::token::TokenKind

*Enum*

**Variants:**
- `Dot` - Either for dotted-key or float
- `Equals` - Key-value separator
- `Comma` - Value separator
- `LeftSquareBracket` - Either array or standard-table start
- `RightSquareBracket` - Either array or standard-table end
- `LeftCurlyBracket` - Inline table start
- `RightCurlyBracket` - Inline table end
- `Whitespace`
- `Comment`
- `Newline`
- `LiteralString`
- `BasicString`
- `MlLiteralString`
- `MlBasicString`
- `Atom` - Anything else
- `Eof`

**Methods:**

- `fn description(self: &Self) -> &'static str`
- `fn encoding(self: &Self) -> Option<Encoding>`

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



