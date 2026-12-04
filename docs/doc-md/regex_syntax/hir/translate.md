**regex_syntax > hir > translate**

# Module: hir::translate

## Contents

**Structs**

- [`Translator`](#translator) - A translator maps abstract syntax to a high level intermediate
- [`TranslatorBuilder`](#translatorbuilder) - A builder for constructing an AST->HIR translator.

---

## regex_syntax::hir::translate::Translator

*Struct*

A translator maps abstract syntax to a high level intermediate
representation.

A translator may be benefit from reuse. That is, a translator can translate
many abstract syntax trees.

A `Translator` can be configured in more detail via a
[`TranslatorBuilder`].

**Methods:**

- `fn new() -> Translator` - Create a new translator using the default configuration.
- `fn translate(self: & mut Self, pattern: &str, ast: &Ast) -> core::result::Result<Hir, crate::Error>` - Translate the given abstract syntax tree (AST) into a high level

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## regex_syntax::hir::translate::TranslatorBuilder

*Struct*

A builder for constructing an AST->HIR translator.

**Methods:**

- `fn new() -> TranslatorBuilder` - Create a new translator builder with a default configuration.
- `fn build(self: &Self) -> Translator` - Build a translator using the current configuration.
- `fn utf8(self: & mut Self, yes: bool) -> & mut TranslatorBuilder` - When disabled, translation will permit the construction of a regular
- `fn line_terminator(self: & mut Self, byte: u8) -> & mut TranslatorBuilder` - Sets the line terminator for use with `(?u-s:.)` and `(?-us:.)`.
- `fn case_insensitive(self: & mut Self, yes: bool) -> & mut TranslatorBuilder` - Enable or disable the case insensitive flag (`i`) by default.
- `fn multi_line(self: & mut Self, yes: bool) -> & mut TranslatorBuilder` - Enable or disable the multi-line matching flag (`m`) by default.
- `fn dot_matches_new_line(self: & mut Self, yes: bool) -> & mut TranslatorBuilder` - Enable or disable the "dot matches any character" flag (`s`) by
- `fn crlf(self: & mut Self, yes: bool) -> & mut TranslatorBuilder` - Enable or disable the CRLF mode flag (`R`) by default.
- `fn swap_greed(self: & mut Self, yes: bool) -> & mut TranslatorBuilder` - Enable or disable the "swap greed" flag (`U`) by default.
- `fn unicode(self: & mut Self, yes: bool) -> & mut TranslatorBuilder` - Enable or disable the Unicode flag (`u`) by default.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> TranslatorBuilder`



