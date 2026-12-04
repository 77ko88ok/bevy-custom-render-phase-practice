**naga > diagnostic_filter**

# Module: diagnostic_filter

## Contents

**Structs**

- [`DiagnosticFilter`](#diagnosticfilter) - A filtering rule that modifies how diagnostics are emitted for shaders.
- [`DiagnosticFilterNode`](#diagnosticfilternode) - Represents a single parent-linking node in a tree of [`DiagnosticFilter`]s backed by a

**Enums**

- [`FilterableTriggeringRule`](#filterabletriggeringrule) - A filterable triggering rule in a [`DiagnosticFilter`].
- [`Severity`](#severity) - A severity set on a [`DiagnosticFilter`].
- [`StandardFilterableTriggeringRule`](#standardfilterabletriggeringrule) - A filterable triggering rule in a [`DiagnosticFilter`].

---

## naga::diagnostic_filter::DiagnosticFilter

*Struct*

A filtering rule that modifies how diagnostics are emitted for shaders.

<https://www.w3.org/TR/WGSL/#diagnostic-filter>

**Fields:**
- `new_severity: Severity`
- `triggering_rule: FilterableTriggeringRule`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## naga::diagnostic_filter::DiagnosticFilterNode

*Struct*

Represents a single parent-linking node in a tree of [`DiagnosticFilter`]s backed by a
[`crate::Arena`].

A single element of a _tree_ of diagnostic filter rules stored in
[`crate::Module::diagnostic_filters`]. When nodes are built by a front-end, module-applicable
filter rules are chained together in runs based on parse site.  For instance, given the
following:

- Module-applicable rules `a` and `b`.
- Rules `c` and `d`, applicable to an entry point called `c_and_d_func`.
- Rule `e`, applicable to an entry point called `e_func`.

The tree would be represented as follows:

```text
a <- b
     ^
     |- c <- d
     |
     \- e
```

...where:

- `d` is the first leaf consulted by validation in `c_and_d_func`.
- `e` is the first leaf consulted by validation in `e_func`.

**Fields:**
- `inner: DiagnosticFilter`
- `parent: Option<crate::Handle<DiagnosticFilterNode>>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## naga::diagnostic_filter::FilterableTriggeringRule

*Enum*

A filterable triggering rule in a [`DiagnosticFilter`].

<https://www.w3.org/TR/WGSL/#filterable-triggering-rules>

**Variants:**
- `Standard(StandardFilterableTriggeringRule)`
- `Unknown(alloc::boxed::Box<str>)`
- `User(alloc::boxed::Box<[alloc::boxed::Box<str>; 2]>)`

**Methods:**

- `fn display_wgsl_ident(self: &Self) -> impl Trait` - [`Display`] this rule's identifiers in WGSL.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## naga::diagnostic_filter::Severity

*Enum*

A severity set on a [`DiagnosticFilter`].

<https://www.w3.org/TR/WGSL/#diagnostic-severity>

**Variants:**
- `Off`
- `Info`
- `Warning`
- `Error`

**Methods:**

- `fn from_wgsl_ident(s: &str) -> Option<Self>` - Convert from a sentinel word in WGSL into its associated [`Severity`], if possible.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## naga::diagnostic_filter::StandardFilterableTriggeringRule

*Enum*

A filterable triggering rule in a [`DiagnosticFilter`].

<https://www.w3.org/TR/WGSL/#filterable-triggering-rules>

**Variants:**
- `DerivativeUniformity`

**Methods:**

- `fn from_wgsl_ident(s: &str) -> Option<Self>` - Convert from a sentinel word in WGSL into its associated
- `fn to_wgsl_ident(self: Self) -> &'static str` - Maps this [`StandardFilterableTriggeringRule`] into the sentinel word associated with it in

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



