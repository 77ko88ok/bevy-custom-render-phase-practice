**bevy_ptr > MovingPtr**

# Module: MovingPtr

## Contents

**Functions**

- [`assign_to`](#assign_to) - Writes the value pointed to by this pointer into `dst`.
- [`move_field`](#move_field) - Creates a [`MovingPtr`] for a specific field within `self`.

---

## bevy_ptr::MovingPtr::assign_to

*Function*

Writes the value pointed to by this pointer into `dst`.

The value previously stored at `dst` will be dropped.

This has the same semantics as a normal `*dst = ...` assignment.

```rust
fn assign_to(self: Self, dst: & mut T)
```



## bevy_ptr::MovingPtr::move_field

*Function*

Creates a [`MovingPtr`] for a specific field within `self`.

This function is explicitly made for deconstructive moves.

The correct `byte_offset` for a field can be obtained via [`core::mem::offset_of`].

# Safety
 - `f` must return a non-null pointer to a valid field inside `T`
 - If `A` is [`Aligned`], then `T` must not be `repr(packed)`
 - `self` should not be accessed or dropped as if it were a complete value after this function returns.
   Other fields that have not been moved out of may still be accessed or dropped separately.
 - This function cannot alias the field with any other access, including other calls to [`move_field`]
   for the same field, without first calling [`forget`] on it first.

A result of the above invariants means that any operation that could cause `self` to be dropped while
the pointers to the fields are held will result in undefined behavior. This requires extra caution
around code that may panic. See the example below for an example of how to safely use this function.

# Example

```
use core::mem::offset_of;
use bevy_ptr::{MovingPtr, move_as_ptr};
# struct FieldAType(usize);
# struct FieldBType(usize);
# struct FieldCType(usize);
# fn insert<T>(_ptr: MovingPtr<'_, T>) {}

struct Parent {
  field_a: FieldAType,
  field_b: FieldBType,
  field_c: FieldCType,
}

let parent = Parent {
   field_a: FieldAType(0),
   field_b: FieldBType(0),
   field_c: FieldCType(0),
};

// Converts `parent` into a `MovingPtr`.
move_as_ptr!(parent);

unsafe {
   let field_a = parent.move_field(|ptr| &raw mut (*ptr).field_a);
   let field_b = parent.move_field(|ptr| &raw mut (*ptr).field_b);
   let field_c = parent.move_field(|ptr| &raw mut (*ptr).field_c);
   // Each call to insert may panic! Ensure that `parent_ptr` cannot be dropped before
   // calling them!
   core::mem::forget(parent);
   insert(field_a);
   insert(field_b);
   insert(field_c);
}
```

[`forget`]: core::mem::forget
[`move_field`]: Self::move_field

```rust
fn move_field<U, impl Fn(*mut T) -> *mut U>(self: &Self, f: impl Trait) -> MovingPtr<'a, U, A>
```



