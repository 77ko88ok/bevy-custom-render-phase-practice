**logos > lexer**

# Module: lexer

## Contents

**Structs**

- [`Lexer`](#lexer) - `Lexer` is the main struct of the crate that allows you to read through a
- [`SpannedIter`](#spannediter) - Iterator that pairs tokens with their position in the source.

**Type Aliases**

- [`Span`](#span) - Byte range in the source.

---

## logos::lexer::Lexer

*Struct*

`Lexer` is the main struct of the crate that allows you to read through a
`Source` and produce tokens for enums implementing the `Logos` trait.

**Generic Parameters:**
- 'source
- Token

**Fields:**
- `extras: <Token as >::Extras` - Extras associated with the `Token`.

**Methods:**

- `fn new(source: &'source <Token as >::Source) -> Self` - Create a new `Lexer`.
- `fn with_extras(source: &'source <Token as >::Source, extras: <Token as >::Extras) -> Self` - Create a new `Lexer` with the provided `Extras`.
- `fn source(self: &Self) -> &'source <Token as >::Source` - Source from which this Lexer is reading tokens.
- `fn spanned(self: Self) -> SpannedIter<'source, Token>` - Wrap the `Lexer` in an [`Iterator`](https://doc.rust-lang.org/std/iter/trait.Iterator.html)
- `fn span(self: &Self) -> Span` - Get the range for the current token in `Source`.
- `fn slice(self: &Self) -> <<Token as >::Source as Source>::Slice` - Get a string slice of the current token.
- `fn remainder(self: &Self) -> <<Token as >::Source as Source>::Slice` - Get a slice of remaining source, starting at the end of current token.
- `fn morph<Token2>(self: Self) -> Lexer<'source, Token2>` - Turn this lexer into a lexer for a new token type.
- `fn bump(self: & mut Self, n: usize)` - Bumps the end of currently lexed token by `n` bytes.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut fmt::Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<Result<Token, <Token as >::Error>>`



## logos::lexer::Span

*Type Alias*: `core::ops::Range<usize>`

Byte range in the source.



## logos::lexer::SpannedIter

*Struct*

Iterator that pairs tokens with their position in the source.

Look at [`Lexer::spanned`](./struct.Lexer.html#method.spanned) for documentation.

**Generic Parameters:**
- 'source
- Token

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut Lexer<'source, Token>`
- **Deref**
  - `fn deref(self: &Self) -> &Lexer<'source, Token>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



