**toml_parser > parser > document**

# Module: parser::document

## Contents

**Functions**

- [`parse_document`](#parse_document) - Parse lexed tokens into [`Event`][super::Event]s
- [`parse_key`](#parse_key) - Parse lexed tokens into [`Event`][super::Event]s
- [`parse_simple_key`](#parse_simple_key) - Parse lexed tokens into [`Event`][super::Event]s
- [`parse_value`](#parse_value) - Parse lexed tokens into [`Event`][super::Event]s

---

## toml_parser::parser::document::parse_document

*Function*

Parse lexed tokens into [`Event`][super::Event]s

```rust
fn parse_document(tokens: &[crate::lexer::Token], receiver: & mut dyn EventReceiver, error: & mut dyn ErrorSink)
```



## toml_parser::parser::document::parse_key

*Function*

Parse lexed tokens into [`Event`][super::Event]s

```rust
fn parse_key(tokens: &[crate::lexer::Token], receiver: & mut dyn EventReceiver, error: & mut dyn ErrorSink)
```



## toml_parser::parser::document::parse_simple_key

*Function*

Parse lexed tokens into [`Event`][super::Event]s

```rust
fn parse_simple_key(tokens: &[crate::lexer::Token], receiver: & mut dyn EventReceiver, error: & mut dyn ErrorSink)
```



## toml_parser::parser::document::parse_value

*Function*

Parse lexed tokens into [`Event`][super::Event]s

```rust
fn parse_value(tokens: &[crate::lexer::Token], receiver: & mut dyn EventReceiver, error: & mut dyn ErrorSink)
```



