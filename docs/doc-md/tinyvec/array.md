**tinyvec > array**

# Module: array

## Contents

**Traits**

- [`Array`](#array) - A trait for types that are an array.

---

## tinyvec::array::Array

*Trait*

A trait for types that are an array.

An "array", for our purposes, has the following properties:
* Owns some number of elements.
* The element type can be generic, but must implement [`Default`].
* The capacity is fixed at compile time, based on the implementing type.
* You can get a shared or mutable slice to the elements.

You are generally **not** expected to need to implement this yourself. It is
already implemented for all array lengths.

## Safety Reminder

Just a reminder: this trait is 100% safe, which means that `unsafe` code
**must not** rely on an instance of this trait being correct.

**Methods:**

- `Item`: The type of the items in the thing.
- `CAPACITY`: The number of slots in the thing.
- `as_slice`: Gives a shared slice over the whole thing.
- `as_slice_mut`: Gives a unique slice over the whole thing.
- `default`: Create a default-initialized instance of ourself, similar to the



