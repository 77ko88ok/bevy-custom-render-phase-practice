**bitvec > mem**

# Module: mem

## Contents

**Functions**

- [`bits_of`](#bits_of) - Counts the number of bits in a value of type `T`.
- [`elts`](#elts) - # Bit Storage Calculator

**Traits**

- [`BitRegister`](#bitregister) - # Register Descriptions

---

## bitvec::mem::BitRegister

*Trait*

# Register Descriptions

This trait describes the unsigned integer types that can be manipulated in a
target processor’s general-purpose registers. It has no bearing on the processor
instructions or registers used to interact with the memory bus, and solely
exists to describe integers that can exist on a system.

**Methods:**

- `INDX`: The number of bits required to store an index in the range `0 .. BITS`.
- `MASK`: A mask over all bits that can be used as an index within the element.
- `ALL`: The literal `!0`.



## bitvec::mem::bits_of

*Function*

Counts the number of bits in a value of type `T`.

```rust
fn bits_of<T>() -> usize
```



## bitvec::mem::elts

*Function*

# Bit Storage Calculator

Computes the number of `T` elements required to store some number of bits. `T`
must be an unsigned integer type and cannot have padding bits, but this
restriction cannot be placed on `const fn`s yet.

## Parameters

- `bits`: The number of bits being stored in a `[T]` array.

## Returns

A minimal `N` in `[T; N]` that is not less than `bits`.

As this is a `const` function, when `bits` is also a `const` expression, it can
be used to compute the size of an array type, such as
`[u32; elts::<u32>(BITS)]`.

## Examples

```rust
use bitvec::mem as bv_mem;

assert_eq!(bv_mem::elts::<u8>(10), 2);
assert_eq!(bv_mem::elts::<u8>(16), 2);

let arr: [u16; bv_mem::elts::<u16>(20)] = [0; 2];
```

```rust
fn elts<T>(bits: usize) -> usize
```



