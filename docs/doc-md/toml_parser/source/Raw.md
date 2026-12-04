**toml_parser > source > Raw**

# Module: source::Raw

## Contents

**Functions**

- [`decode_comment`](#decode_comment)
- [`decode_key`](#decode_key)
- [`decode_newline`](#decode_newline)
- [`decode_scalar`](#decode_scalar)
- [`decode_whitespace`](#decode_whitespace)

---

## toml_parser::source::Raw::decode_comment

*Function*

```rust
fn decode_comment(self: &Self, error: & mut dyn ErrorSink)
```



## toml_parser::source::Raw::decode_key

*Function*

```rust
fn decode_key(self: &Self, output: & mut dyn StringBuilder, error: & mut dyn ErrorSink)
```



## toml_parser::source::Raw::decode_newline

*Function*

```rust
fn decode_newline(self: &Self, error: & mut dyn ErrorSink)
```



## toml_parser::source::Raw::decode_scalar

*Function*

```rust
fn decode_scalar(self: &Self, output: & mut dyn StringBuilder, error: & mut dyn ErrorSink) -> crate::decoder::scalar::ScalarKind
```



## toml_parser::source::Raw::decode_whitespace

*Function*

```rust
fn decode_whitespace(self: &Self, _error: & mut dyn ErrorSink)
```



