**radium**

# Module: radium

## Contents

**Modules**

- [`marker`](#marker) - Marker traits used by [`Radium`].
- [`types`](#types) - Best-effort atomic types

**Macros**

- [`if_atomic`](#if_atomic) - Conditional compilation based on the presence of atomic instructions.

**Traits**

- [`Radium`](#radium) - A maybe-atomic shared mutable fundamental type `T`.

---

## radium::Radium

*Trait*

A maybe-atomic shared mutable fundamental type `T`.

This trait is implemented by both the [atomic wrapper] type for `T`, and by
[`Cell<T>`], providing a consistent interface for interacting with the two
types.

This trait provides methods predicated on marker traits for the underlying
fundamental. Only types which can be viewed as sequences of bits may use the
functions for bit-wise arithmetic, and only types which can be used as
integers may use the functions for numeric arithmetic. Use of these methods
on insufficient underlying types (for example, `Radium::fetch_and` on an
atomic or cell-wrapped pointer) will cause a compiler error.

[atomic wrapper]: core::sync::atomic
[`Cell<T>`]: core::cell::Cell

**Methods:**

- `Item`
- `new`: Creates a new value of this type.
- `fence`: If the underlying value is atomic, calls [`fence`] with the given
- `get_mut`: Returns a mutable reference to the underlying value.
- `into_inner`: Consumes the wrapper and returns the contained value.
- `load`: Load a value from this object.
- `store`: Store a value in this object.
- `swap`: Swap with the value stored in this object.
- `compare_and_swap`: Stores a value into this object if the currently-stored value is the
- `compare_exchange`: Stores a value into this object if the currently-stored value is the
- `compare_exchange_weak`: Stores a value into this object if the currently-stored value is the
- `fetch_and`: Performs a bitwise "and" on the currently-stored value and the argument
- `fetch_nand`: Performs a bitwise "nand" on the currently-stored value and the argument
- `fetch_or`: Performs a bitwise "or" on the currently-stored value and the argument
- `fetch_xor`: Performs a bitwise "xor" on the currently-stored value and the argument
- `fetch_add`: Adds `value` to the currently-stored value, wrapping on overflow, and
- `fetch_sub`: Subtracts `value` from the currently-stored value, wrapping on
- `fetch_update`: Fetches the value, and applies a function to it that returns an



## radium::if_atomic

*Declarative Macro*

Conditional compilation based on the presence of atomic instructions.

This macro allows you to write `if`/`else` clauses, evaluated at
compile-time, that test the presence of atomic instructions and preserve or
destroy their guarded code accordingly.

The `if atomic(WIDTH)` test preserves the contents of its block when the
target architecture has atomic instructions for the requested `WIDTH`, and
removes them from the syntax tree when the target does not. If an `else`
clause is provided, the contents of the `else` block are used as a
substitute when the `if` is destroyed.

This macro can be used in any position. When it is used in item or statement
position, it can contain multiple `if` clauses, and each will be evaluated
in turn. Expression and type positions can only accept exactly one code
span, and so may only have exactly one `if`/`else` clause. An `else` clause
is required here so that the macro will always expand to something; an empty
expansion is a parse error.

# Macro Syntax

The macro contents `if atomic() {} else {}` are part of the macro
invocation. Only the contents of the two blocks are actual Rust code.

The acceptable arguments to `atomic()` are:

- `8`
- `16`
- `32`
- `64`
- `ptr`
- `bool`: alias for `8`
- `size`: alias for `ptr`

In addition, the `atomic()` test can be inverted, as `!atomic()`, to reverse
the preserve/destroy behavior of the `if` and `else` blocks.

# Examples

This demonstrates the use of `if_atomic!` to produce multiple statements,
and then to produce a single type-name.

```rust
radium::if_atomic! {
  if atomic(size) { use core::sync::atomic::AtomicUsize; }
  if !atomic(size) { use core::cell::Cell; }
}

struct RadiumRc<T: ?Sized> {
  strong: radium::if_atomic! {
    if atomic(ptr) { AtomicUsize }
    else { Cell<usize> }
  },
  weak: radium::types::RadiumUsize,
  data: T,
}
```

```rust
macro_rules! if_atomic {
    ( if atomic(8) { $($a:tt)* } $( else { $($b:tt)* } )? $( if $($rest:tt)* )? ) => { ... };
    ( if atomic(16) { $($a:tt)* } $( else { $($b:tt)* } )? $( if $($rest:tt)* )? ) => { ... };
    ( if atomic(32) { $($a:tt)* } $( else { $($b:tt)* } )? $( if $($rest:tt)* )? ) => { ... };
    ( if atomic(64) { $($a:tt)* } $( else { $($b:tt)* } )? $( if $($rest:tt)* )? ) => { ... };
    ( if atomic(ptr) { $($a:tt)* } $( else { $($b:tt)* } )? $( if $($rest:tt)* )? ) => { ... };
    ( if atomic(bool) $($rest:tt)* ) => { ... };
    ( if atomic(size) $($rest:tt)* ) => { ... };
    ( if ! atomic( $t:tt ) { $($a:tt)* } $( else { $($b:tt)* } )? $( if $($rest:tt)* )? ) => { ... };
}
```



## Module: marker

Marker traits used by [`Radium`].



## Module: types

Best-effort atomic types

This module exports `RadiumType` aliases that map to the `AtomicType` on
targets that have it, or `Cell<type>` on targets that do not. This alias can
be used as a consistent name for crates that need portable names for
non-portable types.



