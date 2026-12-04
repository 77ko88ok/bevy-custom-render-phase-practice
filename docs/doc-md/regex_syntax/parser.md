**regex_syntax > parser**

# Module: parser

## Contents

**Structs**

- [`Parser`](#parser) - A convenience parser for regular expressions.
- [`ParserBuilder`](#parserbuilder) - A builder for a regular expression parser.

**Functions**

- [`parse`](#parse) - A convenience routine for parsing a regex using default options.

---

## regex_syntax::parser::Parser

*Struct*

A convenience parser for regular expressions.

This parser takes as input a regular expression pattern string (the
"concrete syntax") and returns a high-level intermediate representation
(the HIR) suitable for most types of analysis. In particular, this parser
hides the intermediate state of producing an AST (the "abstract syntax").
The AST is itself far more complex than the HIR, so this parser serves as a
convenience for never having to deal with it at all.

If callers have more fine grained use cases that need an AST, then please
see the [`ast::parse`] module.

A `Parser` can be configured in more detail via a [`ParserBuilder`].

**Methods:**

- `fn new() -> Parser` - Create a new parser with a default configuration.
- `fn parse(self: & mut Self, pattern: &str) -> Result<hir::Hir, Error>` - Parse the regular expression into a high level intermediate

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## regex_syntax::parser::ParserBuilder

*Struct*

A builder for a regular expression parser.

This builder permits modifying configuration options for the parser.

This type combines the builder options for both the [AST
`ParserBuilder`](ast::parse::ParserBuilder) and the [HIR
`TranslatorBuilder`](hir::translate::TranslatorBuilder).

**Methods:**

- `fn new() -> ParserBuilder` - Create a new parser builder with a default configuration.
- `fn build(self: &Self) -> Parser` - Build a parser from this configuration with the given pattern.
- `fn nest_limit(self: & mut Self, limit: u32) -> & mut ParserBuilder` - Set the nesting limit for this parser.
- `fn octal(self: & mut Self, yes: bool) -> & mut ParserBuilder` - Whether to support octal syntax or not.
- `fn utf8(self: & mut Self, yes: bool) -> & mut ParserBuilder` - When disabled, translation will permit the construction of a regular
- `fn ignore_whitespace(self: & mut Self, yes: bool) -> & mut ParserBuilder` - Enable verbose mode in the regular expression.
- `fn case_insensitive(self: & mut Self, yes: bool) -> & mut ParserBuilder` - Enable or disable the case insensitive flag by default.
- `fn multi_line(self: & mut Self, yes: bool) -> & mut ParserBuilder` - Enable or disable the multi-line matching flag by default.
- `fn dot_matches_new_line(self: & mut Self, yes: bool) -> & mut ParserBuilder` - Enable or disable the "dot matches any character" flag by default.
- `fn crlf(self: & mut Self, yes: bool) -> & mut ParserBuilder` - Enable or disable the CRLF mode flag by default.
- `fn line_terminator(self: & mut Self, byte: u8) -> & mut ParserBuilder` - Sets the line terminator for use with `(?u-s:.)` and `(?-us:.)`.
- `fn swap_greed(self: & mut Self, yes: bool) -> & mut ParserBuilder` - Enable or disable the "swap greed" flag by default.
- `fn unicode(self: & mut Self, yes: bool) -> & mut ParserBuilder` - Enable or disable the Unicode flag (`u`) by default.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## regex_syntax::parser::parse

*Function*

A convenience routine for parsing a regex using default options.

This is equivalent to `Parser::new().parse(pattern)`.

If you need to set non-default options, then use a [`ParserBuilder`].

This routine returns an [`Hir`](hir::Hir) value. Namely, it automatically
parses the pattern as an [`Ast`](ast::Ast) and then invokes the translator
to convert the `Ast` into an `Hir`. If you need access to the `Ast`, then
you should use a [`ast::parse::Parser`].

```rust
fn parse(pattern: &str) -> Result<hir::Hir, crate::Error>
```



