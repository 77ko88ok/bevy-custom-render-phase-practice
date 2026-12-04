**presser > RawAllocation**

# Module: RawAllocation

## Contents

**Functions**

- [`borrow_as_slab`](#borrow_as_slab) - Asserts that we are uniquely borrowing the memory range represented by `self` for

---

## presser::RawAllocation::borrow_as_slab

*Function*

Asserts that we are uniquely borrowing the memory range represented by `self` for
the duration of the borrow, giving us a [`BorrowedRawAllocation`] which implements [`Slab`].

# Safety

Using this method makes some strong guarantees about the contained `base_ptr` and `size`
for the duration of the borrow. See the [safety][`Slab#safety`] documentation for the
[`Slab`] trait for a list of the guarantees you must make to use this method.

Also see the [top-level safety documentation][`crate#safety`]

```rust
fn borrow_as_slab<'a>(self: &'a  mut Self) -> BorrowedRawAllocation<'a>
```



