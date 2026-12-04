**regex_syntax > hir > Hir**

# Module: hir::Hir

## Contents

**Functions**

- [`dot`](#dot) - Returns an HIR expression for `.`.
- [`empty`](#empty) - Returns an empty HIR expression.
- [`fail`](#fail) - Returns an HIR expression that can never match anything. That is,
- [`repetition`](#repetition) - Creates a repetition HIR expression.

---

## regex_syntax::hir::Hir::dot

*Function*

Returns an HIR expression for `.`.

* [`Dot::AnyChar`] maps to `(?su-R:.)`.
* [`Dot::AnyByte`] maps to `(?s-Ru:.)`.
* [`Dot::AnyCharExceptLF`] maps to `(?u-Rs:.)`.
* [`Dot::AnyCharExceptCRLF`] maps to `(?Ru-s:.)`.
* [`Dot::AnyByteExceptLF`] maps to `(?-Rsu:.)`.
* [`Dot::AnyByteExceptCRLF`] maps to `(?R-su:.)`.

# Example

Note that this is a convenience routine for constructing the correct
character class based on the value of `Dot`. There is no explicit "dot"
HIR value. It is just an abbreviation for a common character class.

```
use regex_syntax::hir::{Hir, Dot, Class, ClassBytes, ClassBytesRange};

let hir = Hir::dot(Dot::AnyByte);
let expected = Hir::class(Class::Bytes(ClassBytes::new([
    ClassBytesRange::new(0x00, 0xFF),
])));
assert_eq!(expected, hir);
```

```rust
fn dot(dot: Dot) -> Hir
```



## regex_syntax::hir::Hir::empty

*Function*

Returns an empty HIR expression.

An empty HIR expression always matches, including the empty string.

```rust
fn empty() -> Hir
```



## regex_syntax::hir::Hir::fail

*Function*

Returns an HIR expression that can never match anything. That is,
the size of the set of strings in the language described by the HIR
returned is `0`.

This is distinct from [`Hir::empty`] in that the empty string matches
the HIR returned by `Hir::empty`. That is, the set of strings in the
language describe described by `Hir::empty` is non-empty.

Note that currently, the HIR returned uses an empty character class to
indicate that nothing can match. An equivalent expression that cannot
match is an empty alternation, but all such "fail" expressions are
normalized (via smart constructors) to empty character classes. This is
because empty character classes can be spelled in the concrete syntax
of a regex (e.g., `\P{any}` or `(?-u:[^\x00-\xFF])` or `[a&&b]`), but
empty alternations cannot.

```rust
fn fail() -> Hir
```



## regex_syntax::hir::Hir::repetition

*Function*

Creates a repetition HIR expression.

```rust
fn repetition(rep: Repetition) -> Hir
```



