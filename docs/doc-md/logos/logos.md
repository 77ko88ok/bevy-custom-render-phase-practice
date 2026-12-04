**logos**

# Module: logos

## Contents

**Modules**

- [`source`](#source) - This module contains a bunch of traits necessary for processing byte strings.

**Structs**

- [`Skip`](#skip) - Type that can be returned from a callback, informing the `Lexer`, to skip

**Enums**

- [`Filter`](#filter) - Type that can be returned from a callback, either producing a field
- [`FilterResult`](#filterresult) - Type that can be returned from a callback, either producing a field

**Functions**

- [`skip`](#skip) - Predefined callback that will inform the `Lexer` to skip a definition.

**Traits**

- [`Logos`](#logos) - Trait implemented for an enum representing all tokens. You should never have

---

## logos::Filter

*Enum*

Type that can be returned from a callback, either producing a field
for a token, or skipping it.

# Example

```rust
use logos::{Logos, Filter};

#[derive(Logos, Debug, PartialEq)]
enum Token {
    #[regex(r"[ \n\f\t]+", logos::skip)]
    Ignored,

    #[regex("[0-9]+", |lex| {
        let n: u64 = lex.slice().parse().unwrap();

        // Only emit a token if `n` is an even number
        match n % 2 {
            0 => Filter::Emit(n),
            _ => Filter::Skip,
        }
    })]
    EvenNumber(u64)
}

let tokens: Vec<_> = Token::lexer("20 11 42 23 100 8002").collect();

assert_eq!(
    tokens,
    &[
        Ok(Token::EvenNumber(20)),
        // skipping 11
        Ok(Token::EvenNumber(42)),
        // skipping 23
        Ok(Token::EvenNumber(100)),
        Ok(Token::EvenNumber(8002))
    ]
);
```

**Generic Parameters:**
- T

**Variants:**
- `Emit(T)` - Emit a token with a given value `T`. Use `()` for unit variants without fields.
- `Skip` - Skip current match, analog to [`Skip`](./struct.Skip.html).



## logos::FilterResult

*Enum*

Type that can be returned from a callback, either producing a field
for a token, skipping it, or emitting an error.

# Example

```rust
use logos::{Logos, FilterResult};

#[derive(Debug, PartialEq, Clone, Default)]
enum LexingError {
    NumberParseError,
    NumberIsTen,
    #[default]
    Other,
}

impl From<std::num::ParseIntError> for LexingError {
    fn from(_: std::num::ParseIntError) -> Self {
        LexingError::NumberParseError
    }
}

#[derive(Logos, Debug, PartialEq)]
#[logos(error = LexingError)]
enum Token {
    #[regex(r"[ \n\f\t]+", logos::skip)]
    Ignored,

    #[regex("[0-9]+", |lex| {
        let n: u64 = lex.slice().parse().unwrap();

        // Only emit a token if `n` is an even number.
        if n % 2 == 0 {
            // Emit an error if `n` is 10.
            if n == 10 {
                FilterResult::Error(LexingError::NumberIsTen)
            } else {
                FilterResult::Emit(n)
            }
        } else {
            FilterResult::Skip
        }
    })]
    NiceEvenNumber(u64)
}

let tokens: Vec<_> = Token::lexer("20 11 42 23 100 10").collect();

assert_eq!(
    tokens,
    &[
        Ok(Token::NiceEvenNumber(20)),
        // skipping 11
        Ok(Token::NiceEvenNumber(42)),
        // skipping 23
        Ok(Token::NiceEvenNumber(100)),
        // error at 10
        Err(LexingError::NumberIsTen),
    ]
);
```

**Generic Parameters:**
- T
- E

**Variants:**
- `Emit(T)` - Emit a token with a given value `T`. Use `()` for unit variants without fields.
- `Skip` - Skip current match, analog to [`Skip`](./struct.Skip.html).
- `Error(E)` - Emit a `<Token as Logos>::ERROR` token.



## logos::Logos

*Trait*

Trait implemented for an enum representing all tokens. You should never have
to implement it manually, use the `#[derive(Logos)]` attribute on your enum.

**Methods:**

- `Extras`: Associated type `Extras` for the particular lexer. This can be set using
- `Source`: Source type this token can be lexed from. This will default to `str`,
- `Error`: Error type returned by the lexer. This can be set using
- `lex`: The heart of Logos. Called by the `Lexer`. The implementation for this function
- `lexer`: Create a new instance of a `Lexer` that will produce tokens implementing
- `lexer_with_extras`: Create a new instance of a `Lexer` with the provided `Extras` that will



## logos::Skip

*Struct*

Type that can be returned from a callback, informing the `Lexer`, to skip
current token match. See also [`logos::skip`](./fn.skip.html).

# Example

```rust
use logos::{Logos, Skip};

#[derive(Logos, Debug, PartialEq)]
enum Token<'a> {
    // We will treat "abc" as if it was whitespace.
    // This is identical to using `logos::skip`.
    #[regex(" |abc", |_| Skip, priority = 3)]
    Ignored,

    #[regex("[a-zA-Z]+")]
    Text(&'a str),
}

let tokens: Vec<_> = Token::lexer("Hello abc world").collect();

assert_eq!(
    tokens,
    &[
        Ok(Token::Text("Hello")),
        Ok(Token::Text("world")),
    ],
);
```

**Unit Struct**



## logos::skip

*Function*

Predefined callback that will inform the `Lexer` to skip a definition.

# Example

```rust
use logos::Logos;

#[derive(Logos, Debug, PartialEq)]
enum Token<'a> {
    // We will treat "abc" as if it was whitespace
    #[regex(" |abc", logos::skip, priority = 3)]
    Ignored,

    #[regex("[a-zA-Z]+")]
    Text(&'a str),
}

let tokens: Vec<_> = Token::lexer("Hello abc world").collect();

assert_eq!(
    tokens,
    &[
        Ok(Token::Text("Hello")),
        Ok(Token::Text("world")),
    ],
);
```

```rust
fn skip<'source, Token>(_: & mut Lexer<'source, Token>) -> Skip
```



## Module: source

This module contains a bunch of traits necessary for processing byte strings.

Most notable are:
* `Source` - implemented by default for `&str`, `&[u8]` and wrapper types, used by the `Lexer`.
* `Slice` - slices of `Source`, returned by `Lexer::slice`.



