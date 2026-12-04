**toml_parser**

# Module: toml_parser

## Contents

**Modules**

- [`decoder`](#decoder) - Decode [raw][crate::Raw] TOML values into Rust native types
- [`lexer`](#lexer) - Lex TOML tokens
- [`parser`](#parser) - A TOML push [parser][parse_document]

---

## Module: decoder

Decode [raw][crate::Raw] TOML values into Rust native types

See
- [`Raw::decode_key`][crate::Raw::decode_key]
- [`Raw::decode_scalar`][crate::Raw::decode_scalar]
- [`Raw::decode_whitespace`][crate::Raw::decode_whitespace]
- [`Raw::decode_comment`][crate::Raw::decode_comment]
- [`Raw::decode_newline`][crate::Raw::decode_newline]



## Module: lexer

Lex TOML tokens

To get started, see [`Source::lex`][crate::Source::lex]



## Module: parser

A TOML push [parser][parse_document]

This takes TOML [tokens][crate::lexer::Token] and [emits][EventReceiver] [events][Event].



