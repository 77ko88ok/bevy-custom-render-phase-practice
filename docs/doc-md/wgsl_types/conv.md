**wgsl_types > conv**

# Module: conv

## Contents

**Functions**

- [`conversion_rank`](#conversion_rank) - Implements the [conversion rank algorithm](https://www.w3.org/TR/WGSL/#conversion-rank)
- [`convert`](#convert) - Performs overload resolution when two instances of T are involved (which is the most common).
- [`convert_all`](#convert_all) - See [`convert`]
- [`convert_all_inner_to`](#convert_all_inner_to) - See [`convert`]
- [`convert_all_to`](#convert_all_to) - See [`convert`]
- [`convert_all_ty`](#convert_all_ty) - Performs overload resolution (find the type that all others can be automatically converted to)
- [`convert_inner`](#convert_inner) - See [`convert`]
- [`convert_ty`](#convert_ty) - Performs overload resolution when two instances of T are involved (which is the most common).

**Traits**

- [`Convert`](#convert)

---

## wgsl_types::conv::Convert

*Trait*

**Methods:**

- `convert_to`: Convert an instance to another type, if a feasible conversion exists.
- `convert_inner_to`: Convert an instance by changing its inner type to another.
- `concretize`: Convert an abstract instance to a concrete type.



## wgsl_types::conv::conversion_rank

*Function*

Implements the [conversion rank algorithm](https://www.w3.org/TR/WGSL/#conversion-rank)

```rust
fn conversion_rank(ty1: &crate::Type, ty2: &crate::Type) -> Option<u32>
```



## wgsl_types::conv::convert

*Function*

Performs overload resolution when two instances of T are involved (which is the most common).
it just makes sure that the two instance types are the same. This is sufficient in most cases.

```rust
fn convert<T>(i1: &T, i2: &T) -> Option<(T, T)>
```



## wgsl_types::conv::convert_all

*Function*

See [`convert`]

```rust
fn convert_all<'a, T>(insts: &[T]) -> Option<Vec<T>>
```



## wgsl_types::conv::convert_all_inner_to

*Function*

See [`convert`]

```rust
fn convert_all_inner_to<'a, T>(insts: &[T], ty: &crate::Type) -> Option<Vec<T>>
```



## wgsl_types::conv::convert_all_to

*Function*

See [`convert`]

```rust
fn convert_all_to<'a, T>(insts: &[T], ty: &crate::Type) -> Option<Vec<T>>
```



## wgsl_types::conv::convert_all_ty

*Function*

Performs overload resolution (find the type that all others can be automatically converted to)

```rust
fn convert_all_ty<'a, impl IntoIterator<Item = &'a Type> + 'a>(tys: impl Trait) -> Option<&'a crate::Type>
```



## wgsl_types::conv::convert_inner

*Function*

See [`convert`]

```rust
fn convert_inner<T1, T2>(i1: &T1, i2: &T2) -> Option<(T1, T2)>
```



## wgsl_types::conv::convert_ty

*Function*

Performs overload resolution when two instances of T are involved (which is the most common).
it just makes sure that the two types are the same. This is sufficient in most cases.

```rust
fn convert_ty<'a>(ty1: &'a crate::Type, ty2: &'a crate::Type) -> Option<&'a crate::Type>
```



