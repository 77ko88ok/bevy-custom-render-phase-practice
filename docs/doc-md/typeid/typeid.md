**typeid**

# Module: typeid

## Contents

**Structs**

- [`ConstTypeId`](#consttypeid)

**Functions**

- [`of`](#of)

---

## typeid::ConstTypeId

*Struct*

**Methods:**

- `fn of<T>() -> Self`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Debug**
  - `fn fmt(self: &Self, formatter: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &TypeId) -> bool`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`



## typeid::of

*Function*

```rust
fn of<T>() -> core::any::TypeId
```



