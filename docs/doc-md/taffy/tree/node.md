**taffy > tree > node**

# Module: tree::node

## Contents

**Structs**

- [`NodeId`](#nodeid) - A type representing the id of a single node in a tree of nodes

---

## taffy::tree::node::NodeId

*Struct*

A type representing the id of a single node in a tree of nodes

Internally it is a wrapper around a u64 and a `NodeId` can be converted to and from
and u64 if needed.

**Tuple Struct**: `()`

**Methods:**

- `fn new(val: u64) -> Self` - Create a new NodeId from a u64 value

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(key: DefaultKey) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(raw: usize) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **From**
  - `fn from(raw: u64) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



