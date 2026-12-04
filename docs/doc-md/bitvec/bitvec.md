**bitvec**

# Module: bitvec

## Contents

**Modules**

- [`access`](#access) - # Memory Bus Access Management
- [`array`](#array) - # Statically-Allocated, Fixed-Size, Bit Buffer
- [`boxed`](#boxed) - # Heap-Allocated, Fixed-Size, Bit Buffer
- [`domain`](#domain) - # Memory Region Description
- [`field`](#field) - # Bit-Field Memory Slots
- [`index`](#index) - # Bit Indices
- [`macros`](#macros) - # Constructor Macros
- [`mem`](#mem) - # Memory Element Descriptions
- [`order`](#order) - # In-Element Bit Ordering
- [`prelude`](#prelude) - # Symbol Export
- [`ptr`](#ptr) - # Raw Pointer Implementation
- [`slice`](#slice) - # Bit-Addressable Memory Regions
- [`store`](#store) - # Storage Memory Description
- [`vec`](#vec) - # Dynamically-Allocated, Adjustable-Size, Bit Buffer
- [`view`](#view) - # Bit View Adapters

**Macros**

- [`BitArr`](#bitarr) - # Bit-Array Type Definition
- [`bitarr`](#bitarr) - # Bit-Array Value Constructor
- [`bitbox`](#bitbox) - # Boxed Bit-Slice Constructor
- [`bits`](#bits) - # Bit-Slice Region Constructor
- [`bitvec`](#bitvec) - # Bit-Vector Constructor

---

## bitvec::BitArr

*Declarative Macro*

# Bit-Array Type Definition

Because `BitArray<T, O, const BITS: usize>` is not expressible in stable Rust,
this macro serves the purpose of creating a type definition that expands to a
suitable `BitArray`. It creates the correct, rounded-up, `BitArray` to hold a
requested number of bits in a requested set of ordering/storage parameters.

The macro takes a minimum number of bits to store, and an optional set of
bit-order and bit-store type names, and creates a `BitArray` that satisfies the
request. As this macro is only usable in type position, it is named with
`PascalCase` rather than `snake_case`.

## Examples

You must provide a bit-count; you may optionally provide a storage type, or a
bit-ordering *and* a storage type, as subsequent arguments. When elided, the
type parameters are set to the crate defaut type parameters of `Lsb0` and
`usize`.

```rust
use bitvec::prelude::*;
use core::cell::Cell;

let a: BitArr!(for 100) = BitArray::ZERO;
let b: BitArr!(for 100, in u32) = BitArray::<_>::ZERO;
let c: BitArr!(for 100, in Cell<u16>, Msb0) = BitArray::<_, _>::ZERO;
```

The length expression must be `const`. It may be a literal, a named `const`
item, or a `const` expression, as long as it evaluates to a `usize`. The type
arguments have no restrictions, as long as they are in-scope at the invocation
site and are implementors of [`BitOrder`] and [`BitStore`].

[`BitOrder`]: crate::order::BitOrder
[`BitStore`]: crate::store::BitStore

```rust
macro_rules! BitArr {
    (for $len:expr, in $store:ty, $order:ty $(,)?) => { ... };
    (for $len:expr, in $store:ty $(,)?) => { ... };
    (for $len:expr) => { ... };
}
```



## Module: access

# Memory Bus Access Management

`bitvec` allows a program to produce handles over memory that do not *logically*
alias their bits, but *may* alias their hardware locations. This module provides
a unified interface for memory accesses that can be specialized to handle such
aliased and unaliased events.

The [`BitAccess`] trait provides capabilities to access individual or clustered
bits in memory elements through shared, maybe-aliased, references. Its
implementations are responsible for coördinating synchronization and contention
as needed.

The [`BitSafe`] trait guards [`Radium`] types in order to forbid writing through
shared-only references, and require access to an `&mut` exclusive reference for
modification. This permits other components in the crate that do *not* have
`BitSafe` reference guards to safely mutate a referent element that a `BitSafe`d
reference can observe, while preventing that reference from emitting mutations
of its own.

[`BitAccess`]: self::BitAccess
[`BitSafe`]: self::BitSafe
[`Radium`]: radium::Radium



## Module: array

# Statically-Allocated, Fixed-Size, Bit Buffer

This module defines a port of the [array fundamental][0] and its APIs. The
primary export is the [`BitArray`] structure. This is a thin wrapper over
`[T; N]` that provides a [`BitSlice`] view of its contents and is *roughly*
analogous to the C++ type [`std::bitset<N>`].

See the `BitArray` documentation for more details on its usage.

## Submodules

- `api` contains ports of the standard library’s array type and `core::array`
  module.
- `iter` contains ports of array iteration.
- `ops` defines operator-sigil traits.
- `traits` defines all the other traits.

[0]: https://doc.rust-lang.org/std/primitive.array.html
[`BitArray`]: self::BitArray
[`BitSlice`]: crate::slice::BitSlice
[`std::bitset<N>`]: https://en.cppreference.com/w/cpp/utility/bitset



## bitvec::bitarr

*Declarative Macro*

# Bit-Array Value Constructor

This macro provides a bit-initializer syntax for [`BitArray`] values. It takes a
superset of the [`vec!`] arguments, and is capable of producing bit-arrays in
`const` contexts (for known type parameters).

Like `vec!`, it can accept a sequence of comma-separated bit values, or a
semicolon-separated pair of a bit value and a repetition counter. Bit values may
be any integer or name of a `const` integer, but *should* only be `0` or `1`.

## Argument Syntax

It accepts zero, one, or three prefix arguments:

- `const`: If the first argument to the macro is the keyword `const`, separated
  from remaining arguments by a space, then the macro expands to a
  `const`-expression that can be used in any appropriate context (initializing
  a `static`, a `const`, or passed to a `const fn`). This only works when the
  bit-ordering argument is either implicit, or one of the three tokens that
  `bitvec` can recognize.
- `$order ,`: When this is one of the three literal tokens `LocalBits`, `Lsb0`,
  or `Msb0`, then the macro is able to compute the encoded bit-array contents at
  compile time, including in `const` contexts. When it is anything else, the
  encoding must take place at runtime. The name or path chosen must be in scope
  at the macro invocation site.

  When not provided, this defaults to `Lsb0`.
- `$store ;`: This must be one of `uTYPE`, `Cell<uTYPE>`, `AtomicUTYPE`, or
  `RadiumUTYPE` where `TYPE` is one of `8`, `16`, `32`, `64`, or `size`. The
  macro recognizes this token textually, and does not have access to the type
  system resolver, so it will not accept aliases or qualified paths.

  When not provided, this defaults to `usize`.

The `const` argument can be present or absent independently of the
type-parameter pair. The pair must be either both absent or both present
together.

> Previous versions of `bitvec` supported `$order`-only arguments. This has been
> removed for clarity of use and ease of implementation.

## Examples

```rust
use bitvec::prelude::*;
use core::{cell::Cell, mem};
use radium::types::*;

let a: BitArray = bitarr![0, 1, 0, 0, 1];

let b: BitArray = bitarr![1; 5];
assert_eq!(b.len(), mem::size_of::<usize>() * 8);

let c = bitarr![u16, Lsb0; 0, 1, 0, 0, 1];
let d = bitarr![Cell<u16>, Msb0; 1; 10];
const E: BitArray<[u32; 1], LocalBits> = bitarr![u32, LocalBits; 1; 15];
let f = bitarr![RadiumU32, Msb0; 1; 20];
```

[`BitArray`]: crate::array::BitArray
[`vec!`]: macro@alloc::vec

```rust
macro_rules! bitarr {
    (const Cell<$store:ident>, $order:ident; $($val:expr),* $(,)?) => { ... };
    (const $store:ident, $order:ident; $($val:expr),* $(,)?) => { ... };
    (const $store:ty, $order:ty; $val:expr; $len:expr) => { ... };
    (const $val:expr; $len:expr) => { ... };
    (const $($val:expr),* $(,)?) => { ... };
    (Cell<$store:ident>, $order:ident; $($val:expr),* $(,)?) => { ... };
    (Cell<$store:ident>, $order:path; $($val:expr),* $(,)?) => { ... };
    ($store:ident, $order:ident; $($val:expr),* $(,)?) => { ... };
    ($store:ident, $order:path; $($val:expr),* $(,)?) => { ... };
    ($store:ty, $order:ty; $val:expr; $len:expr) => { ... };
    ($val:expr; $len:expr) => { ... };
    ($($val:expr),* $(,)?) => { ... };
}
```



## bitvec::bitbox

*Declarative Macro*

# Boxed Bit-Slice Constructor

This macro creates encoded `BitSlice` buffers at compile-time, and at run-time
copies them directly into a new heap allocation.

It forwards all of its arguments to [`bitvec!`], and calls
[`BitVec::into_boxed_bitslice`] on the produced `BitVec`.

[`BitVec::into_boxed_bitslice`]: crate::vec::BitVec::into_boxed_bitslice
[`bitvec!`]: macro@crate::bitvec

```rust
macro_rules! bitbox {
    ($($arg:tt)*) => { ... };
}
```



## bitvec::bits

*Declarative Macro*

# Bit-Slice Region Constructor

This macro provides a bit-initializer syntax for [`BitSlice`] reference values.
It takes a superset of the [`vec!`] arguments, and is capable of producing
bit-slices in `const` contexts (for known type parameters).

Like `vec!`, it can accept a sequence of comma-separated bit values, or a
semicolon-separated pair of a bit value and a repetition counter. Bit values may
be any integer or name of a `const` integer, but *should* only be `0` or `1`.

## Argument Syntax

It accepts two modifier prefixes, zero or two type parameters, and the bit
expressions described above.

The modifier prefixes are separated from the remaining arguments by clearspace.

- `static`: If the first argument is the keyword `static`, then this produces a
  `&'static BitSlice` reference bound into a (hidden, unnameable)
  `static BitArray` item. If not, then it produces a stack temporary that the
  Rust compiler automatically extends to have the lifetime of the returned
  reference. Note that non-`static` invocations rely on the compiler’s escape
  analysis, and you should typically not try to move them up the call stack.
- `mut`: If the first argument is the keyword `mut`, then this produces a `&mut`
  writable `BitSlice`.
- `static mut`: These can be combined to create a `&'static mut BitSlice`. It is
  always safe to use this reference, because the `static mut BitArray` it
  creates is concealed and unreachable by any other codepath, and so the
  produced reference is always the sole handle that can reach it.

The next possible arguments are a pair of `BitOrder`/`BitStore` type parameters.

- `$order ,`: When this is one of the three literal tokens `LocalBits`, `Lsb0`,
  or `Msb0`, then the macro is able to compute the encoded bit-array contents at
  compile time, including in `const` contexts. When it is anything else, the
  encoding must take place at runtime. The name or path chosen must be in scope
  at the macro invocation site.

  When not provided, this defaults to `Lsb0`.
- `$store ;`: This must be one of `uTYPE`, `Cell<uTYPE>`, `AtomicUTYPE`, or
  `RadiumUTYPE` where `TYPE` is one of `8`, `16`, `32`, `64`, or `size`. The
  macro recognizes this token textually, and does not have access to the type
  system resolver, so it will not accept aliases or qualified paths.

  When not provided, this defaults to `usize`.

The `static`/`mut` modifiers may be individually present or absent independently
of the type-parameter pair. The pair must be either both absent or both present
together.

> Previous versions of `bitvec` supported $order`-only arguments. This has been
> removed for clarity of use and ease of implementation.

## Safety

Rust considers all `static mut` bindings to be `unsafe` to use. While `bits!`
can prevent *some* of this unsafety by preventing direct access to the created
`static mut` buffer, there are still ways to create multiple names referring to
the same underlying buffer.

```rust,ignore
use bitvec::prelude::*;

fn unsound() -> &'static mut BitSlice<usize, Lsb0> {
  unsafe { bits![static mut 0; 64] }
}

let a = unsound();
let b = unsound();
```

The two names `a` and `b` can be used to produce aliasing `&mut [usize]`
references.

**You must not invoke `bits![static mut …]` in a context where it can be used**
**to create multiple escaping names**. This, and only this, argument combination
of the macro produces a value that requires a call-site `unsafe` block to use.

If you do not use this behavior to create multiple names over the same
underlying buffer, then the macro’s expansion is safe to use, as `bitvec`’s
existing alias-protection behavior suffices.

## Examples

```rust
use bitvec::prelude::*;
use core::cell::Cell;
use radium::types::*;

let a: &BitSlice = bits![0, 1, 0, 0, 1];

let b: &BitSlice = bits![1; 5];
assert_eq!(b.len(), 5);

let c = bits![u16, Lsb0; 0, 1, 0, 0, 1];
let d = bits![static Cell<u16>, Msb0; 1; 10];
let e = unsafe { bits![static mut u32, LocalBits; 0; 15] };
let f = bits![RadiumU32, Msb0; 1; 20];
```

[`BitSlice`]: crate::slice::BitSlice
[`vec!`]: macro@alloc::vec

```rust
macro_rules! bits {
    (static mut Cell<$store:ident>, $order:ty; $val:expr; $len:expr) => { ... };
    (static mut $store:ident, $order:ident; $val:expr; $len:expr) => { ... };
    (static mut Cell<$store:ident>, $order:ident; $($val:expr),* $(,)?) => { ... };
    (static mut $store:ident, $order:ident; $($val:expr),* $(,)?) => { ... };
    (static mut $val:expr; $len:expr) => { ... };
    (static mut $($val:expr),* $(,)?) => { ... };
    (static Cell<$store:ident>, $order:ty; $val:expr; $len:expr) => { ... };
    (static Cell<$store:ident>, $order:ident; $($val:expr),* $(,)?) => { ... };
    (static $store:ident, $order:ident; $val:expr; $len:expr) => { ... };
    (static $val:expr; $len:expr) => { ... };
    (static $store:ident, $order:ident; $($val:expr),* $(,)?) => { ... };
    (static $($val:expr),* $(,)?) => { ... };
    (mut Cell<$store:ident>, $order:ident; $($val:expr),* $(,)?) => { ... };
    (mut Cell<$store:ident>, $order:path; $($val:expr),* $(,)?) => { ... };
    (mut $store:ident, $order:ident; $($val:expr),* $(,)?) => { ... };
    (mut $store:ident, $order:path; $($val:expr),* $(,)?) => { ... };
    (mut $store:ty, $order:ty; $val:expr; $len:expr) => { ... };
    (mut $val:expr; $len:expr) => { ... };
    (mut $($val:expr),* $(,)?) => { ... };
    ($store:ty, $order:ty; $val:expr; $len:expr) => { ... };
    (Cell<$store:ident>, $order:ident; $($val:expr),* $(,)?) => { ... };
    ($store:ident, $order:ident; $($val:expr),* $(,)?) => { ... };
    (Cell<$store:ident>, $order:path; $($val:expr),* $(,)?) => { ... };
    ($store:ident, $order:path; $($val:expr),* $(,)?) => { ... };
    ($val:expr; $len:expr) => { ... };
    ($($val:expr),* $(,)?) => { ... };
}
```



## bitvec::bitvec

*Declarative Macro*

# Bit-Vector Constructor

This macro creates encoded `BitSlice` buffers at compile-time, and at run-time
copies them directly into a new heap allocation.

It forwards all of its arguments to [`bits!`], and calls
[`BitVec::from_bitslice`] on the produced `&BitSlice` expression. While you can
use the `bits!` modifiers, there is no point, as the produced bit-slice is lost
before the macro exits.

[`BitVec::from_bitslice`]: crate::vec::BitVec::from_bitslice
[`bits!`]: macro@crate::bits

```rust
macro_rules! bitvec {
    ($store:ty, $order:ty; $val:expr; $len:expr) => { ... };
    (Cell<$store:ident>, $order:ident $($rest:tt)*) => { ... };
    ($val:expr; $len:expr) => { ... };
    ($($arg:tt)*) => { ... };
}
```



## Module: boxed

# Heap-Allocated, Fixed-Size, Bit Buffer

This module defines an analogue to `Box<[bool]>`, as `Box<BitSlice>` cannot be
constructed or used in any way. Like `Box<[T]>`, this is a heap allocation that
can modify its contents, but cannot resize the collection. The `BitBox` value is
an owning [`*BitSlice`] pointer, and can be used to access its contents without
any decoding.

You should generally prefer [`BitVec`] or [`BitArray`]; however, very large
`BitArrays` are likely better served being copied into a `BitBox` rather than
being boxed themselves when moved into the heap.

[`BitArray`]: crate::array::BitArray
[`BitVec`]: crate::vec::BitVec
[`*BitSlice`]: crate::slice::BitSlice



## Module: domain

# Memory Region Description

This module bridges the abstract [`BitSlice`] region to real memory by
segmenting any bit-slice along its maybe-aliased and known-unaliased boundaries.
This segmentation applies to both bit-slice and ordinary-element views of
memory, and can be used to selectively remove alias restrictions or to enable
access to the underlying memory with ordinary types.

The four enums in this module all intentionally have the same variants by name
and shape, in order to maintain textual consistency.

## Memory Layout Model

Any bit-slice resident in memory has one of two major kinds, which the enums in
this module refer to as `Enclave` and `Region`

### Enclave

An `Enclave` layout occurs when a bit-slice is contained entirely within a
single memory element, and does not include either the initial or final semantic
index in its span.

```text
[ 7 | 6 | 5 | 4 | 3 | 2 | 1 | 0 ]
[     ^^^^^^^^^^^^^^^^^^^^^     ]
```

In an 8-bit element, a bit-slice is considered to be an `Enclave` if it is
contained entirely in the marked interior bits, and touches *neither* bit 7 nor
bit 0. Wider elements may touch interior byte boundaries, and only restrict bits
0 and `width - 1`.

### Region

A `Region` layout occurs when a bit-slice consists of:

- zero or one half-spanned head element (excludes bit 0, includes `width - 1`)
- zero or more fully-spanned elements body (includes both 0 and `width - 1`)
- zero or one half-spanned tail element (includes bit 0, excludes `width - 1`)

Each of these three sections is optionally present independently of the other
two. That is, in the following three bytes, all of the following bit-slices have
the `Region` layout:

```text
[ 7 6 5 4 3 2 1 0 ] [ 7 6 5 4 3 2 1 0 ] [ 7 6 5 4 3 2 1 0 ]
[                                                         ]

[         h h h h                                         ]
[                     b b b b b b b b                     ]
[                                         t t t t         ]

[         h h h h     t t t t                             ]

[         h h h h     b b b b b b b b                     ]
[                     b b b b b b b b     t t t t         ]
[         h h h h     b b b b b b b b     t t t t         ]
```

1. The empty bit-slice is a region with all of its segments blank.
1. A bit-slice with one element that touches `width - 1` but not 0 has a head,
   but no body or tail.
1. A bit-slice that touches both `0` and `width - 1` of any number of elements
   has a body, but no head or tail.
1. A bit-slice with one element that touches 0 but not `width - 1` has a tail,
   but no head or body.
1. A bit-slice with two elements, that touches neither 0 of the first nor
   `width - 1` of the second (but by definition `width - 1` of the first and 0
   of the second; bit-slices are contiguous) has a head and tail, but no body.

The final three rows show how the individual segments can be composed to
describe all possible bit-slices.

## Aliasing Awareness

The contiguity property of `BitSlice` combines with the `&`/`&mut` exclusion
rules of the Rust language to provide additional information about the state of
the program that allows a given bit-slice to exist.

Specifically, any well-formed Rust program knows that *if* a bit-slice is able
to produce a `Region.body` segment, *then* that body is not aliased by `bitvec`,
and can safely transition to the `T::Unalias` state. Alias-permitting types like
`Cell` and the atomics will never change their types (because `bitvec` cannot
know that there are no views to a region other than what it has been given), but
a tainted `BitSlice<O, u8::Alias>` bit-slice can revert its interior body back
to `u8` and no longer require the alias tainting.

The head and tail segments do not retain their history, and cannot tell whether
they have been created by splitting or by shrinking, so they do not change their
types at all.

## Raw Memory Access

The [`BitDomain`] enum only splits a bit-slice along these boundaries, and
allows a bit-slice view to safely shed aliasing protection added to it by
[`.split_at_mut()`].

The [`Domain`] enum completely sheds its bit-precision views, and reverts to
ordinary element accesses. The body segment is an ordinary Rust slice with no
additional information or restriction; it can be freely used without regard for
any of `bitvec`’s constraints.

In order to preserve the rules that any given bit-slice can never be used to
affect bits outside of its own view of memory, the underlying memory of the head
and tail segments is only made accessible through a [`PartialElement`] reference
guard. This guard is an opaque proxy to the memory location, and holds both a
reference and the bit-mask required to prevent reading from or writing to the
bits outside the scope of the originating bit-slice.

## Generics

This module, and the contents of [`ptr`], make extensive use of a trait-level
mutability and reference tracking system in order to reduce code duplication and
provide a more powerful development environment than would be achieved with
macros.

As such, the trait bounds on types in this module are more intense than the
standard `<T, O>` fare in the crate’s main data structures. However, they are
only ever instantiated with shared or exclusive references, and all of the
bounds are a much more verbose way of saying “a reference, that is maybe-mut and
maybe-slice, of `T`”.

User code does not need to be aware of any of this: the `BitSlice` APIs that
call into this module always result in structures where the complex bounds are
reduced to ordinary slice references.

[`BitDomain`]: BitDomain
[`BitSlice`]: crate::slice::BitSlice
[`Domain`]: Domain
[`PartialElement`]: PartialElement
[`ptr`]: crate::ptr
[`.split_at_mut()`]: crate::slice::BitSlice::split_at_mut



## Module: field

# Bit-Field Memory Slots

This module implements a load/store protocol for [`BitSlice`] regions that
enables them to act as if they were a storage slot for integers. Implementations
of the [`BitField`] trait provide behavior similar to C and C++ language
bit-fields. While any `BitSlice<T, O>` instantiation is able to provide this
behavior, the lack of specialization in the language means that it is instead
only implemented for `BitSlice<T, Lsb0>` and `BitSlice<T, Msb0>` in order to
gain a performance advantage.

## Batched Behavior

Bit-field behavior can be simulated using `BitSlice`’s existing APIs; however,
the inherent methods are all required to operate on each bit individually in
sequence. In addition to the semantic load/store behavior this module describes,
it also implements it in a way that takes advantage of the contiguity properties
of the `Lsb0` and `Msb0` orderings in order to maximize how many bits are
transferred in each cycle of the overall operation.

This is most efficient when using `BitSlice<usize, O>` as the storage bit-slice,
or using `.load::<usize>()` or `.store::<usize>()` as the transfer type.

## Bit-Slice Storage and Integer Value Relationships

`BitField` permits any type of integer, *including signed integers*, to be
stored into or loaded out of a `BitSlice<T, _>` with any storage type `T`. While
the examples in this module will largely use `u8`, just to keep the text
concise, `BitField` is tested, and will work correctly, for any combination of
types.

`BitField` implementations use the processor’s own concept of integer registers
to operate. As such, the byte-wise memory access patters for types wider than
`u8` depends on your processor’s byte endianness, as well as which `BitField`
method, and which [`BitOrder`] type parameter, you are using.

`BitField` only operates within processor registers; traffic of `T` elements
between the memory bank and the processor register is controlled entirely by the
processor.

If you do not want to introduce the processor’s byte endianness as a variable
that affects the in-memory representation of stored integers, use
`BitSlice<u8, _>` as the bit-field storage type. In particular,
`BitSlice<u8, Msb0>` will fill memory in a way that intuitively matches what
most debuggers show when inspecting memory.

On the other hand, if you do not care about memory representation and just need
fast storage of less than an entire integer, `BitSlice<Lsb0, usize>` is likely
your best bet. As always, the choice of type parameters is a trade-off with
different advantages for each combination, which is why `bitvec` refuses to make
the choice for you.

### Signed Behavior

The length of the `BitSlice` that stores a value is considered to be the width
of that value when it is loaded back out. As such, storing an `i16` into a
bit-slice of length `12` means that the stored value has type `i12`.

When calling `.load::<i16>()` on a 12-bit slice, the load will detect the sign
bit of the `i12` value and sign-extend it to `i16`. This means that storing
`2048i16` into a 12-bit slice and then loading it back out into an `i16` will
produce `-2048i16` (negative), not `2048i16` (positive), because `1 << 11` is
the sign bit.

`BitField` **does not** record the true sign bit of an integer being stored, and
will not attempt to set the sign bit of the narrowed value in storage. Storing
`-127i8` (`0b1000_0001`) into a 7-bit slice will load `1i8`.

## Register Bit Order Preservation

The implementations in this module assume that the bits within a *value* being
transferred into or out of a bit-slice should not be re-ordered. While the
implementations will segment a value in order to make it fit into bit-slice
storage, and will order those *segments* in memory according to their type
parameter and specific trait method called, each segment will remain
individually unmodified.

If we consider the value `0b100_1011`, segmented at the underscore, then the
segments `0b100` and `0b1011` will be present somewhere in the bit-slice that
stores them. They may be shifted within an element or re-ordered across
elements, but each segment will not be changed.

## Endianness

`bitvec` uses the `BitOrder` trait to describe the order of bits within a single
memory element. This ordering is independent of, and does not consider, the
ordering of memory elements in a sequence; `bitvec` is always “little-endian” in
this regard: lower indices are in lower memory addresses, higher indices are in
higher memory addresses.

However, `BitField` is *explicitly* aware of multiple storage elements in
sequence. It is by design able to allow combinations such as
`<BitSlice<u8, Lsb0> as BitField>::store_be::<u32>`. Even where the storage and
value types are the same, or the value is narrower, the bit-slice may be spread
across multiple elements and must segment the value across them.

The `_be` and `_le` orderings on `BitField` method names refer to the numeric
significance of *bit-slice storage elements*.

In `_be` methods, lower-address storage elements will hold more-significant
segments of the value, and higher-address storage will hold less-significant.

In `_le` methods, lower-address storage elements will hold *less*-significant
segments of the value, and higher-address storage will hold *more*-significant.

Consider again the value `0b100_1011`, segmented at the underscore. When used
with `.store_be()`, it will be placed into memory as `[0b…100…, 0b…1011…]`; when
used with `.store_le()`, it will be placed into memory as `[0b…1011…, 0b…100…]`.

## Bit-Ordering Behaviors

The `_be` and `_le` suffices select the ordering of storage elements in memory.
The other critical aspect of the `BitField` memory behavior is selecting
*which bits* in a storage element are used when a bit-slice has partial
elements.

When `BitSlice<_, Lsb0>` produces a [`Domain::Region`], its `head` is in the
most-significant bits of its element and its `tail` is in the least-significant
bits. When `BitSlice<_, Msb0>` produces a `Region`, its `head` is in the
*least*-significant bits, and its `tail` is in the *most*-significant bits.

You can therefore use these combinations of `BitOrder` type parameter and
`BitField` method suffix to select exactly the memory behavior you want for a
storage region.

Each implementation of `BitField` has documentation showing exactly what its
memory layout looks like, with code examples and visual inspections of memory.
This documentation is likely collapsed by default when viewing the trait docs;
be sure to use the `[+]` button to expand it!

[`BitField`]: self::BitField
[`BitOrder`]: crate::order::BitOrder
[`BitSlice`]: crate::slice::BitSlice
[`Domain::Region`]: crate::domain::Domain::Region



## Module: index

# Bit Indices

This module provides well-typed counters for working with bit-storage registers.
The session types encode a strict chain of custody for translating semantic
indices within [`BitSlice`] regions into real effects in memory.

The main advantage of types within this module is that they provide
register-dependent range requirements for counter values, making it impossible
to have an index out of bounds for a register. They also create a sequence of
type transformations that assure the library about the continued validity of
each value in its surrounding context.

By eliminating public constructors from arbitrary integers, `bitvec` can
guarantee that only it can produce initial values, and only trusted functions
can transform their numeric values or types, until the program reaches the
property that it requires. This chain of assurance means that memory operations
can be confident in the correctness of their actions and effects.

## Type Sequence

The library produces [`BitIdx`] values from region computation. These types
cannot be publicly constructed, and are only ever the result of pointer
analysis. As such, they rely on the correctness of the memory regions provided
to library entry points, and those entry points can leverage the Rust type
system to ensure safety there.

`BitIdx` is transformed to [`BitPos`] through the [`BitOrder`] trait. The
[`order`] module provides verification functions that implementors can use to
demonstrate correctness. `BitPos` is the basis type that describes memory
operations, and is used to create the selection masks [`BitSel`] and
[`BitMask`].

## Usage

The types in this module should only be used by client crates in their test
suites. They have no other purpose, and conjuring values for them is potentially
memory-unsafe.

[`BitIdx`]: self::BitIdx
[`BitMask`]: self::BitMask
[`BitOrder`]: crate::order::BitOrder
[`BitPos`]: self::BitPos
[`BitSel`]: self::BitSel
[`BitSlice`]: crate::slice::BitSlice
[`order`]: crate::order



## Module: macros

# Constructor Macros

This module provides macros that can be used to create `bitvec` data buffers at
compile time. Each data structure has a corresponding macro:

- `BitSlice` has [`bits!`]
- `BitArray` has [`bitarr!`] (and [`BitArr!`] to produce type expressions)
- `BitBox` has [`bitbox!`]
- `BitVec` has [`bitvec!`]

These macros take a sequence of bit literals, as well as some optional control
prefixes, and expand to code that is generally solvable at compile-time. The
provided bit-orderings `Lsb0` and `Msb0` have implementations that can be used
in `const` contexts, while third-party user-provided orderings cannot be used in
`const` contexts but almost certainly *can* be const-folded by LLVM.

The sequences are encoded into element literals during compilation, and will be
correctly encoded into the target binary. This is even true for targets with
differing byte-endianness than the host compiler.

See each macro for documentation on its invocation syntax. The general pattern
is `[modifier] [T, O;] bits…`. The modifiers influence the nature of the
produced binding, the `[T, O;]` pair provides type parameters when the default
is undesirable, and the `bits…` provides the actual contents of the data
buffer.

[`BitArr!`]: macro@crate::BitArr
[`bitarr!`]: macro@crate::bitarr
[`bitbox!`]: macro@crate::bitbox
[`bits!`]: macro@crate::bits
[`bitvec!`]: macro@crate::bitvec



## Module: mem

# Memory Element Descriptions

This module describes the memory integers and processor registers used to hold
and manipulate `bitvec` data buffers.

The [`BitRegister`] trait marks the unsigned integers that correspond to
processor registers, and can therefore be used for buffer control. The integers
that are not `BitRegister` can be composed from register values, but are not
able to be used in buffer type parameters.

[`BitRegister`]: self::BitRegister



## Module: order

# In-Element Bit Ordering

The `bitvec` memory model is designed to separate the semantic ordering of bits
in an abstract memory space from the electrical ordering of latches in real
memory. This module provides the bridge between the two domains with the
[`BitOrder`] trait and implementations of it.

The `BitOrder` trait bridges semantic indices (marked by the [`BitIdx`] type) to
electrical position counters (morked by the [`BitPos`] type) or selection masks
(marked by the [`BitSel`] and [`BitMask`] types).

Because `BitOrder` is open for client crates to implement, this module also
provides verification functions for the test suite that ensure a given
`BitOrder` implementation is correct for all the register types that it will
govern. See the [`verify_for_type`] or [`verify`] functions for more
information.

[`BitIdx`]: crate::index::BitIdx
[`BitMask`]: crate::index::BitMask
[`BitOrder`]: self::BitOrder
[`BitPos`]: crate::index::BitPos
[`BitSel`]: crate::index::BitSel
[`verify`]: self::verify
[`verify_for_type`]: self::verify_for_type



## Module: prelude

# Symbol Export

This module collects the general public API into a single place for bulk import,
as `use bitvec::prelude::*;`, without polluting the root namespace of the crate.

This provides all the data structure types and macros, as well as the two traits
needed to operate them as type parameters, by name. It also imports extension
traits without naming them, so that their methods are available but their trait
names are not.



## Module: ptr

# Raw Pointer Implementation

This provides `bitvec`-internal pointer types and a mirror of the [`core::ptr`]
module.

It contains the following types:

- [`BitPtr`] is a raw-pointer to exactly one bit.
- [`BitRef`] is a proxy reference to exactly one bit.
- `BitSpan` is the encoded form of the `*BitSlice` pointer and `&BitSlice`
  reference. It is not publicly exposed, but it serves as the foundation of
  `bitvec`’s ability to describe memory regions.

It also provides ports of the free functions available in `core::ptr`, as well
as some utilities for bridging ordinary Rust pointers into `bitvec`.

You should generally not use the contents of this module; `BitSlice` provides
more convenience and has stronger abilities to optimize performance.

[`BitPtr`]: self::BitPtr
[`BitRef`]: self::BitRef
[`core::ptr`]: core::ptr



## Module: slice

# Bit-Addressable Memory Regions

This module defines the [`BitSlice`] region, which forms the primary export item
of the crate. It is a region of memory that addresses each bit individually, and
is analogous to the slice language item. See `BitSlice`’s documentation for
information on its use.

The other data structures `bitvec` offers are built atop `BitSlice`, and follow
the development conventions outlined in this module. Because the API surface for
`bitvec` data structures is so large, they are broken into a number of common
submodules:

- `slice` defines the `BitSlice` data structure, its inherent methods
  that are original to `bitvec`, as well as some free functions.
- `slice::api` defines ports of the `impl<T> [T]` inherent blocks from
  `core::slice`.
- `slice::iter` contains all the logic used to iterate across `BitSlices`,
  including ports of `core::slice` iterators.
- `slice::ops` contains implementations of `core::ops` traits that power
  operator sigils.
- `slice::traits` contains all the other trait implementations.
- `slice::tests` contains unit tests for `BitSlice` inherent methods.

Additionally, `slice` has a submodule unique to it: `specialization` contains
override functions that provide faster behavior on known `BitOrder`
implementations. Since the other data structures `Deref` to it, they do not need
to implement bit-order specializations of their own.

All ports of language or standard-library items have an `## Original` section in
their documentation that links to the item they are porting, and possibly an
`## API Differences` that explains why the `bitvec` item is not a drop-in
replacement.

[`BitSlice`]: self::BitSlice



## Module: store

# Storage Memory Description

This module defines the `bitvec` memory model used to interface bit-slice
regions to raw memory, and manage type-state changes as demanded by the region
descriptor.

The [`BitStore`] trait is the primary type-level description of `bitvec` views
of the memory space and provides the runtime system that drives the crate memory
model.

## Memory Model

`bitvec` considers all memory within [`BitSlice`] regions as if it were composed
of discrete bits, each divisible and independent from its neighbors, just as the
Rust memory model considers elements `T` in a slice `[T]`. Much as ordinary byte
slices `[u8]` provide an API where each byte is distinct and independent from
its neighbors, but the underlying processor silicon clusters them in words and
cachelines, both the processor silicon *and* the Rust compiler require that bits
in a `BitSlice` be grouped into memory elements, and collectively subjected to
aliasing rules within their batch.

`bitvec` manages this through the `BitStore` trait. It is implemented on three
type families available from the Rust standard libraries:

- [unsigned integers]
- [atomic] unsigned integers
- [`Cell`] wrappers of unsigned integers

`bitvec` receives memory regions typed with one of these families and wraps it
in one of its data structures based on the `BitSlice` region. The target
processor is responsible for handling any contention between `T: BitStore`
memory elements; this is irrelevant to the `bitvec` model. `bitvec` is solely
responsible for proving to the Rust compiler that all memory accesses through
its types are correctly managed according to the `&`/`&mut` shared/exclusion
reference model, and the [`UnsafeCell`] shared-mutation model.

Through `BitStore`, `bitvec` is able to demonstrate that `&mut BitSlice`
references to a region of *bits* have no other `BitSlice` references capable of
viewing those bits. However, multiple `&mut BitSlice` references may view the
same underlying memory element, which is undefined behavior in the Rust compiler
unless additional synchronization and mutual exclusion is provided to prevent
racing writes and unsynchronized reads.

As such, `BitStore` provides a closed type-system graph that the `BitSlice`
region API uses to mark events that can induce aliasing over memory locations.
When a `&mut BitSlice<_, T>` typed with an ordinary unsigned integer uses any of
the APIs that call [`.split_at_mut()`], it transitions its `BitStore` parameter
to `&mut BitSlice<_, T::Alias>`. The [`::Alias`] associated type is always a
type that manages aliasing references to a single memory location: either an
[atomic] unsigned integer `T` or a [`Cell<T>`][`Cell`]. The Rust standard
library guarantees that these types will behave correctly when multiple
references to a single location attempt to perform memory transactions.

The atomic and `Cell` types stay as themselves when [`BitSlice`] introduces
aliasing conditions, as they are already alias-aware.

Foreign implementations of `BitStore` are required to follow the conventions
used here: unsynchronized storage types must create marker newtypes over an
appropriate synchronized type for `::Alias` and uphold the “only `&mut` has
write permission” rule, while synchronized storage types do not need to perform
these transitions, but may never transition to an unsynchronized type either.

The `bitvec` memory description model as implemented in the [`domain`] module is
able to perform the inverse transition: where a `BitSlice` can demonstrate a
static awareness that the `&`/`&mut` exclusion rules are satisfied for a
particular element slice `[T]`, it may apply the [`::Unalias`] marker to undo
any `::Alias`ing, and present a type that has no more aliasing protection than
that with which the memory region was initially declared.

Namely, this means that the [atomic] and [`Cell`] wrappers will *never* be
removed from a region that had them before it was given to `bitvec`, while a
region of ordinary integers may regain the ability to be viewed without
synchrony  guards if `bitvec` can prove safety in the `domain` module.

In order to retain `bitvec`’s promise that an `&mut BitSlice<_, T>` has the sole
right of observation for all bits in its region, the unsigned integers alias to
a crate-internal wrapper over the alias-capable standard-library types. This
wrapper forbids mutation through shared references, so two [`BitSlice`]
references that alias a memory location, but do not overlap in bits, may not be
coërced to interfere with each other.

[atomic]: core::sync::atomic
[unsigned integers]: core::primitive
[`BitSlice`]: crate::slice::BitSlice
[`BitStore`]: self::BitStore
[`Cell`]: core::cell::Cell
[`UnsafeCell`]: core::cell::UnsafeCell
[`domain`]: crate::domain
[`::Alias`]: self::BitStore::Alias
[`::Unalias`]: self::BitStore::Unalias



## Module: vec

# Dynamically-Allocated, Adjustable-Size, Bit Buffer

This module defines the [`BitVec`] buffer and its associated support code.

`BitVec` is analogous to [`Vec<bool>`] in its use of dynamic memory allocation
and its relationship to the [`BitSlice`] type. Most of the interesting work to
be done on a bit sequence is actually implemented in `BitSlice`, with `BitVec`
itself largely only containing interfaces to the memory allocator.

## Original

[`vec`](mod@alloc::vec)

[`BitVec`]: crate::vec::BitVec
[`BitSlice`]: crate::slice::BitSlice
[`Vec<bool>`]: alloc::vec::Vec



## Module: view

# Bit View Adapters

This module provides extension traits that view ordinary memory as
bit-addressable.

The [`&BitSlice`][0] type is a reference view over memory managed elsewhere. The
inherent constructors are awkward to call, as they require function syntax and
a redundant type argument (the `T: BitStore` parameter is already known by the
data being viewed). As an alternative, the [`BitView`] trait provides methods
on `BitStore` scalars and arrays that are more convenient to create `BitSlice`
reference views.

Additionally, [`BitViewSized`], [`AsBits`], and [`AsMutBits`] inform the type
system about types that can be used as [`BitArray`] storage, immutably viewed as
bits, or mutably viewed as bits, respectively.

[0]: crate::slice::BitSlice
[`AsBits`]: self::AsBits
[`AsMutBits`]: self::AsMutBits
[`BitArray`]: crate::array::BitArray
[`BitView`]: self::BitView
[`BitViewSized`]: self::BitViewSized



