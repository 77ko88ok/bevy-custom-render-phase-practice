**regex_syntax > ast > print**

# Module: ast::print

## Contents

**Structs**

- [`Printer`](#printer) - A printer for a regular expression abstract syntax tree.

---

## regex_syntax::ast::print::Printer

*Struct*

A printer for a regular expression abstract syntax tree.

A printer converts an abstract syntax tree (AST) to a regular expression
pattern string. This particular printer uses constant stack space and heap
space proportional to the size of the AST.

This printer will not necessarily preserve the original formatting of the
regular expression pattern string. For example, all whitespace and comments
are ignored.

**Methods:**

- `fn new() -> Printer` - Create a new printer.
- `fn print<W>(self: & mut Self, ast: &Ast, wtr: W) -> fmt::Result` - Print the given `Ast` to the given writer. The writer must implement

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



