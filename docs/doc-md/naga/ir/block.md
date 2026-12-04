**naga > ir > block**

# Module: ir::block

## Contents

**Structs**

- [`Block`](#block) - A code block is a vector of statements, with maybe a vector of spans.

---

## naga::ir::block::Block

*Struct*

A code block is a vector of statements, with maybe a vector of spans.

**Methods:**

- `fn new() -> Self`
- `fn from_vec(body: Vec<Statement>) -> Self`
- `fn with_capacity(capacity: usize) -> Self`
- `fn push(self: & mut Self, end: Statement, span: Span)`
- `fn extend(self: & mut Self, item: Option<(Statement, Span)>)`
- `fn extend_block(self: & mut Self, other: Self)`
- `fn append(self: & mut Self, other: & mut Self)`
- `fn cull<R>(self: & mut Self, range: R)`
- `fn splice<R>(self: & mut Self, range: R, other: Self)`
- `fn span_into_iter(self: Self) -> impl Trait`
- `fn span_iter(self: &Self) -> impl Trait`
- `fn span_iter_mut(self: & mut Self) -> impl Trait`
- `fn is_empty(self: &Self) -> bool`
- `fn len(self: &Self) -> usize`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &[Statement]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(body: Vec<Statement>) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut [Statement]`



