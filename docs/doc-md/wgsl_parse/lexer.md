**wgsl_parse > lexer**

# Module: lexer

## Contents

**Structs**

- [`Lexer`](#lexer)
- [`LexerState`](#lexerstate)

**Enums**

- [`Token`](#token)

**Functions**

- [`recognize_template_list`](#recognize_template_list) - Returns `true` if the source starts with a valid template list.

**Traits**

- [`TokenIterator`](#tokeniterator)

---

## wgsl_parse::lexer::Lexer

*Struct*

**Generic Parameters:**
- 's

**Methods:**

- `fn new(source: &'s str) -> Self`

**Traits:** TokenIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## wgsl_parse::lexer::LexerState

*Struct*

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgsl_parse::lexer::Token

*Enum*

**Variants:**
- `EntryPointTryTemplateList`
- `EntryPointTranslationUnit`
- `EntryPointGlobalDecl`
- `EntryPointLiteral`
- `EntryPointGlobalDirective`
- `EntryPointExpression`
- `EntryPointStatement`
- `EntryPointImportStatement`
- `LineComment`
- `BlockComment`
- `Ignored`
- `SymAnd`
- `SymAndAnd`
- `SymArrow`
- `SymAttr`
- `SymForwardSlash`
- `SymBang`
- `SymBracketLeft`
- `SymBracketRight`
- `SymBraceLeft`
- `SymBraceRight`
- `SymColon`
- `SymComma`
- `SymEqual`
- `SymEqualEqual`
- `SymNotEqual`
- `SymGreaterThan`
- `SymGreaterThanEqual`
- `SymShiftRight`
- `SymLessThan`
- `SymLessThanEqual`
- `SymShiftLeft`
- `SymModulo`
- `SymMinus`
- `SymMinusMinus`
- `SymPeriod`
- `SymPlus`
- `SymPlusPlus`
- `SymOr`
- `SymOrOr`
- `SymParenLeft`
- `SymParenRight`
- `SymSemicolon`
- `SymStar`
- `SymTilde`
- `SymUnderscore`
- `SymXor`
- `SymPlusEqual`
- `SymMinusEqual`
- `SymTimesEqual`
- `SymDivisionEqual`
- `SymModuloEqual`
- `SymAndEqual`
- `SymOrEqual`
- `SymXorEqual`
- `SymShiftRightAssign`
- `SymShiftLeftAssign`
- `KwAlias`
- `KwBreak`
- `KwCase`
- `KwConst`
- `KwConstAssert`
- `KwContinue`
- `KwContinuing`
- `KwDefault`
- `KwDiagnostic`
- `KwDiscard`
- `KwElse`
- `KwEnable`
- `KwFalse`
- `KwFn`
- `KwFor`
- `KwIf`
- `KwLet`
- `KwLoop`
- `KwOverride`
- `KwRequires`
- `KwReturn`
- `KwStruct`
- `KwSwitch`
- `KwTrue`
- `KwVar`
- `KwWhile`
- `Ident(String)`
- `ReservedWord(String)`
- `AbstractInt(i64)`
- `AbstractFloat(f64)`
- `I32(i32)`
- `U32(u32)`
- `F32(f32)`
- `F16(f32)`
- `TemplateArgsStart`
- `TemplateArgsEnd`
- `I64(i64)`
- `U64(u64)`
- `F64(f64)`
- `KwPublic`
- `KwPrivate`
- `SymColonColon`
- `KwSelf`
- `KwSuper`
- `KwPackage`
- `KwAs`
- `KwImport`

**Methods:**

- `fn is_trivia(self: &Self) -> bool`
- `fn is_symbol(self: &Self) -> bool`
- `fn is_keyword(self: &Self) -> bool`
- `fn is_numeric_literal(self: &Self) -> bool`

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Logos**
  - `fn lex(lex: & mut ::logos::Lexer<'s, Self>) -> core::option::Option<core::result::Result<Self, <Self as ::logos::Logos>::Error>>`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result` - This display implementation is used for error messages.
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgsl_parse::lexer::TokenIterator

*Trait*



## wgsl_parse::lexer::recognize_template_list

*Function*

Returns `true` if the source starts with a valid template list.

## Specification

[3.9. Template Lists](https://www.w3.org/TR/WGSL/#template-lists-sec)

Contrary to the specification [template list discovery algorithm], this function also
checks that the template is syntactically valid (syntax: [*template_list*]).

[template list discovery algorigthm]: https://www.w3.org/TR/WGSL/#template-list-discovery
[*template_list*]: https://www.w3.org/TR/WGSL/#syntax-template_list

```rust
fn recognize_template_list(source: &str) -> bool
```



