**wgsl_parse**

# Module: wgsl_parse

## Contents

**Modules**

- [`error`](#error)
- [`lexer`](#lexer) - Prefer using [`crate::parse_str`]. You shouldn't need to manipulate the lexer.
- [`parser`](#parser)
- [`span`](#span)
- [`syntax`](#syntax) - A syntax tree for WGSL and WESL files. The root of the tree is [`TranslationUnit`].

---

## Module: error



## Module: lexer

Prefer using [`crate::parse_str`]. You shouldn't need to manipulate the lexer.



## Module: parser



## Module: span



## Module: syntax

A syntax tree for WGSL and WESL files. The root of the tree is [`TranslationUnit`].

The syntax tree closely mirrors WGSL spec syntax while allowing language extensions.

## Strictness

This syntax tree is rather strict, meaning it cannot represent most syntactically
incorrect programs. But it is only syntactic, meaning it doesn't perform many
contextual checks: for example, certain attributes can only appear in certain places,
or declarations have different constraints depending on where they appear.

## WESL Extensions

WESL extensions are enabled with the `imports`, `generics`, `attributes` and `condcomp`. Read more about WESL at <https://wesl-lang.dev>.

## Design considerations

The parsing is not designed to be primarily efficient, but flexible and correct.
It is made with the ultimate goal to implement spec-compliant language extensions.



