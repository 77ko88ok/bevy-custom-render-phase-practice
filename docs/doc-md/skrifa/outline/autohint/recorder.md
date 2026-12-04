**skrifa > outline > autohint > recorder**

# Module: outline::autohint::recorder

## Contents

**Structs**

- [`EdgeHint`](#edgehint) - Hinting information for an edge.
- [`PointHint`](#pointhint) - Hinting information for a point.

**Enums**

- [`EdgeAction`](#edgeaction) - Hinting action for an edge.
- [`HintAction`](#hintaction) - Hinting action for a point or an edge.
- [`PointAction`](#pointaction) - Hinting action for a point.

---

## skrifa::outline::autohint::recorder::EdgeAction

*Enum*

Hinting action for an edge.

**Variants:**
- `Blue`
- `BlueAnchor`
- `Anchor`
- `Adjust`
- `Link`
- `Stem`
- `Serif`
- `SerifAnchor`
- `SerifLink1`
- `SerifLink2`
- `Bound`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## skrifa::outline::autohint::recorder::EdgeHint

*Struct*

Hinting information for an edge.

**Fields:**
- `action: EdgeAction`
- `dimension: crate::outline::autohint::topo::Dimension`
- `edge_index: u16`
- `edge2_index: Option<u16>`
- `edge3_index: Option<u16>`
- `lower_bound_index: Option<u16>`
- `upper_bound_index: Option<u16>`
- `blue: Option<crate::outline::autohint::topo::BlueProvenance>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## skrifa::outline::autohint::recorder::HintAction

*Enum*

Hinting action for a point or an edge.

**Variants:**
- `Point(PointHint)`
- `Edge(EdgeHint)`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## skrifa::outline::autohint::recorder::PointAction

*Enum*

Hinting action for a point.

**Variants:**
- `IpBefore`
- `IpAfter`
- `IpOn`
- `IpBetween`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## skrifa::outline::autohint::recorder::PointHint

*Struct*

Hinting information for a point.

**Fields:**
- `action: PointAction`
- `dimension: crate::outline::autohint::topo::Dimension`
- `point_index: u16`
- `edge_index: Option<u16>`
- `edge2_index: Option<u16>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



