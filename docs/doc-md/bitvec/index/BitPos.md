**bitvec > index > BitPos**

# Module: index::BitPos

## Contents

**Functions**

- [`new`](#new) - Wraps a counter value as a known-good position within an `R` register.
- [`new_unchecked`](#new_unchecked) - Wraps a counter value as an assumed-good position within an `R`
- [`select`](#select) - Computes the bit selector corresponding to `self`.

---

## bitvec::index::BitPos::new

*Function*

Wraps a counter value as a known-good position within an `R` register.

## Parameters

- `pos`: The counter value to mark as a position. This must be in the
  range `0 .. R::BITS`.

## Returns

This returns `Some(pos)` when it is in the valid range `0 .. R::BITS`,
and `None` when it is not.

```rust
fn new(pos: u8) -> Option<Self>
```



## bitvec::index::BitPos::new_unchecked

*Function*

Wraps a counter value as an assumed-good position within an `R`
register.

## Parameters

- `value`: The counter value to mark as a position. This must be in the
  range `0 .. R::BITS`.

## Returns

This unconditionally marks `pos` as a valid bit-position.

## Safety

If the `pos` value is outside the valid range, then the program is
incorrect. Debug builds will panic; release builds do not inspect the
value or specify a behavior.

```rust
fn new_unchecked(pos: u8) -> Self
```



## bitvec::index::BitPos::select

*Function*

Computes the bit selector corresponding to `self`.

This is always `1 << self.pos`.

```rust
fn select(self: Self) -> BitSel<R>
```



