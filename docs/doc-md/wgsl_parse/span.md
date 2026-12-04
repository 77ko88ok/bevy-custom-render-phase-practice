**wgsl_parse > span**

# Module: span

## Contents

**Structs**

- [`Span`](#span)
- [`Spanned`](#spanned)

**Type Aliases**

- [`Id`](#id)

---

## wgsl_parse::span::Id

*Type Alias*: `u32`



## wgsl_parse::span::Span

*Struct*

**Fields:**
- `start: usize` - The lower bound of the span (inclusive).
- `end: usize` - The upper bound of the span (exclusive).

**Methods:**

- `fn new(range: Range<usize>) -> Self`
- `fn range(self: &Self) -> Range<usize>`
- `fn extend(self: &Self, other: Span) -> Self`

**Traits:** Eq, Copy

**Trait Implementations:**

- **From**
  - `fn from(value: Range<usize>) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgsl_parse::span::Spanned

*Struct*

**Generic Parameters:**
- T

**Methods:**

- `fn new(node: T, span: Span) -> Self`
- `fn new_boxed(node: Box<T>, span: Span) -> Self`
- `fn span(self: &Self) -> Span`
- `fn node(self: &Self) -> &T`
- `fn node_mut(self: & mut Self) -> & mut T`
- `fn into_inner(self: Self) -> T`

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **AsRef**
  - `fn as_ref(self: &Self) -> &T`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **SyntaxNode**
  - `fn span(self: &Self) -> Option<Span>`
  - `fn ident(self: &Self) -> Option<Ident>`
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut T`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **From**
  - `fn from(value: (Span, Box<T>)) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **From**
  - `fn from(value: T) -> Self`



