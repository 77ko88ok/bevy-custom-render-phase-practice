**toml_parser > lexer**

# Module: lexer

## Contents

**Structs**

- [`Lexer`](#lexer) - Lex TOML [tokens][Token]

---

## toml_parser::lexer::Lexer

*Struct*

Lex TOML [tokens][Token]

To get started, see [`Source::lex`][crate::Source::lex]

**Generic Parameters:**
- 'i

**Methods:**

- `fn into_vec(self: Self) -> Vec<Token>`

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



