**regex_syntax > ast > parse**

# Module: ast::parse

## Contents

**Structs**

- [`Parser`](#parser) - A regular expression parser.
- [`ParserBuilder`](#parserbuilder) - A builder for a regular expression parser.

---

## regex_syntax::ast::parse::Parser

*Struct*

A regular expression parser.

This parses a string representation of a regular expression into an
abstract syntax tree. The size of the tree is proportional to the length
of the regular expression pattern.

A `Parser` can be configured in more detail via a [`ParserBuilder`].

**Methods:**

- `fn new() -> Parser` - Create a new parser with a default configuration.
- `fn parse(self: & mut Self, pattern: &str) -> core::result::Result<Ast, ast::Error>` - Parse the regular expression into an abstract syntax tree.
- `fn parse_with_comments(self: & mut Self, pattern: &str) -> core::result::Result<ast::WithComments, ast::Error>` - Parse the regular expression and return an abstract syntax tree with

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## regex_syntax::ast::parse::ParserBuilder

*Struct*

A builder for a regular expression parser.

This builder permits modifying configuration options for the parser.

**Methods:**

- `fn new() -> ParserBuilder` - Create a new parser builder with a default configuration.
- `fn build(self: &Self) -> Parser` - Build a parser from this configuration with the given pattern.
- `fn nest_limit(self: & mut Self, limit: u32) -> & mut ParserBuilder` - Set the nesting limit for this parser.
- `fn octal(self: & mut Self, yes: bool) -> & mut ParserBuilder` - Whether to support octal syntax or not.
- `fn ignore_whitespace(self: & mut Self, yes: bool) -> & mut ParserBuilder` - Enable verbose mode in the regular expression.
- `fn empty_min_range(self: & mut Self, yes: bool) -> & mut ParserBuilder` - Allow using `{,n}` as an equivalent to `{0,n}`.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> ParserBuilder`
- **Clone**
  - `fn clone(self: &Self) -> Self`



