# toml_parser

TOML lexer and parser

Characteristics:
- Error recovery
- Lazy validation
- `forbid(unsafe)` by default, requiring the `unsafe` feature otherwise
- `no_std` support, including putting users in charge of allocation choices (including not
  allocating)

Full parsing is broken into three phases:
1. [Lexing tokens][lexer]
2. [Parsing tokens][parser] (push parser)
3. Organizing the physical layout into the logical layout,
   including [decoding keys and values][decoder]

## Modules

### [`toml_parser`](toml_parser.md)

*3 modules*

### [`decoder`](decoder.md)

*1 enum, 1 trait*

### [`decoder::scalar`](decoder/scalar.md)

*2 enums*

### [`error`](error.md)

*1 enum, 1 struct, 1 trait*

### [`lexer`](lexer.md)

*1 struct*

### [`lexer::token`](lexer/token.md)

*1 enum, 1 struct*

### [`parser::document`](parser/document.md)

*4 functions*

### [`parser::event`](parser/event.md)

*1 enum, 1 trait, 3 structs*

### [`source`](source.md)

*1 trait, 3 structs*

### [`source::Raw`](source/Raw.md)

*5 functions*

### [`source::Source`](source/Source.md)

*1 function*

### [`source::sealed`](source/sealed.md)

*1 trait*

