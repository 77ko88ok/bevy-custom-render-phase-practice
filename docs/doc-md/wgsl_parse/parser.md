**wgsl_parse > parser**

# Module: parser

## Contents

**Functions**

- [`parse_str`](#parse_str) - Parse a string into a syntax tree ([`TranslationUnit`]).
- [`parse_tokens`](#parse_tokens) - Parse a token stream into a syntax tree.
- [`recognize_template_list`](#recognize_template_list)

---

## wgsl_parse::parser::parse_str

*Function*

Parse a string into a syntax tree ([`TranslationUnit`]).

Identical to [`TranslationUnit::from_str`].

```rust
fn parse_str(source: &str) -> Result<TranslationUnit, crate::error::Error>
```



## wgsl_parse::parser::parse_tokens

*Function*

Parse a token stream into a syntax tree.

Low-level implementation, you probably don't want to use this. See [`parse_str`].

The `entrypoint` parameter must be one of the `EntryPointXXX` tokens, which tells the
parser which syntax node to expect. It returns the [`ParseEntryPoint`] union type.

```rust
fn parse_tokens<impl TokenIterator>(lexer: impl Trait, entrypoint: crate::Token) -> Result<ParseEntryPoint, crate::error::Error>
```



## wgsl_parse::parser::recognize_template_list

*Function*

```rust
fn recognize_template_list<impl TokenIterator>(lexer: impl Trait) -> Result<(), crate::error::Error>
```



