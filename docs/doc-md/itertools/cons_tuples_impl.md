**itertools > cons_tuples_impl**

# Module: cons_tuples_impl

## Contents

**Structs**

- [`ConsTuplesFn`](#constuplesfn)

**Functions**

- [`cons_tuples`](#cons_tuples) - Create an iterator that maps for example iterators of

**Type Aliases**

- [`ConsTuples`](#constuples) - An iterator that maps an iterator of tuples like

---

## itertools::cons_tuples_impl::ConsTuples

*Type Alias*: `crate::adaptors::map::MapSpecialCase<I, ConsTuplesFn>`

An iterator that maps an iterator of tuples like
`((A, B), C)` to an iterator of `(A, B, C)`.

Used by the `iproduct!()` macro.



## itertools::cons_tuples_impl::ConsTuplesFn

*Struct*

**Unit Struct**



## itertools::cons_tuples_impl::cons_tuples

*Function*

Create an iterator that maps for example iterators of
`((A, B), C)` to `(A, B, C)`.

```rust
fn cons_tuples<I>(iterable: I) -> ConsTuples<<I as >::IntoIter>
```



