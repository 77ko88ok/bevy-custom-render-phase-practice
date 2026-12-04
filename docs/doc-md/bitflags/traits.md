**bitflags > traits**

# Module: traits

## Contents

**Structs**

- [`Flag`](#flag) - A defined flags value that may be named or unnamed.

**Traits**

- [`Bits`](#bits) - A bits type that can be used as storage for a flags type.
- [`Flags`](#flags) - A set of defined flags using a bits type as storage.
- [`Primitive`](#primitive)
- [`PublicFlags`](#publicflags) - A trait for referencing the `bitflags`-owned internal type

---

## bitflags::traits::Bits

*Trait*

A bits type that can be used as storage for a flags type.

**Methods:**

- `EMPTY`: A value with all bits unset.
- `ALL`: A value with all bits set.



## bitflags::traits::Flag

*Struct*

A defined flags value that may be named or unnamed.

**Generic Parameters:**
- B

**Methods:**

- `fn new(name: &'static str, value: B) -> Self` - Define a flag.
- `fn name(self: &Self) -> &'static str` - Get the name of this flag.
- `fn value(self: &Self) -> &B` - Get the flags value of this flag.
- `fn is_named(self: &Self) -> bool` - Whether the flag is named.
- `fn is_unnamed(self: &Self) -> bool` - Whether the flag is unnamed.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bitflags::traits::Flags

*Trait*

A set of defined flags using a bits type as storage.

## Implementing `Flags`

This trait is implemented by the [`bitflags`](macro.bitflags.html) macro:

```
use bitflags::bitflags;

bitflags! {
    struct MyFlags: u8 {
        const A = 1;
        const B = 1 << 1;
    }
}
```

It can also be implemented manually:

```
use bitflags::{Flag, Flags};

struct MyFlags(u8);

impl Flags for MyFlags {
    type Bits = u8;

    const FLAGS: &'static [Flag<Self>] = &[
        Flag::new("A", MyFlags(1)),
        Flag::new("B", MyFlags(1 << 1)),
    ];

    fn bits(&self) -> Self::Bits {
        self.0
    }

    fn from_bits_retain(bits: Self::Bits) -> Self {
        MyFlags(bits)
    }
}
```

## Using `Flags`

The `Flags` trait can be used generically to work with any flags types. In this example,
we can count the number of defined named flags:

```
# use bitflags::{bitflags, Flags};
fn defined_flags<F: Flags>() -> usize {
    F::FLAGS.iter().filter(|f| f.is_named()).count()
}

bitflags! {
    struct MyFlags: u8 {
        const A = 1;
        const B = 1 << 1;
        const C = 1 << 2;

        const _ = !0;
    }
}

assert_eq!(3, defined_flags::<MyFlags>());
```

**Methods:**

- `FLAGS`: The set of defined flags.
- `Bits`: The underlying bits type.
- `empty`: Get a flags value with all bits unset.
- `all`: Get a flags value with all known bits set.
- `all_named`: Get a flags value with all bits from named flags set.
- `known_bits`: Get the known bits from a flags value.
- `unknown_bits`: Get the unknown bits from a flags value.
- `contains_unknown_bits`: This method will return `true` if any unknown bits are set.
- `bits`: Get the underlying bits value.
- `from_bits`: Convert from a bits value.
- `from_bits_truncate`: Convert from a bits value, unsetting any unknown bits.
- `from_bits_retain`: Convert from a bits value exactly.
- `from_name`: Get a flags value with the bits of a flag with the given name set.
- `iter`: Yield a set of contained flags values.
- `iter_names`: Yield a set of contained named flags values.
- `iter_defined_names`: Yield a set of all named flags defined by [`Self::FLAGS`].
- `iter_equal_names`: Get an iterator over all defined names for this flags value.
- `is_empty`: Whether all bits in this flags value are unset.
- `is_all`: Whether all known bits in this flags value are set.
- `intersects`: Whether any set bits in `other` are also set in `self`.
- `contains`: Whether all set bits in `other` are also set in `self`.
- `truncate`: Remove any unknown bits from the flags.
- `insert`: The bitwise or (`|`) of the bits in `self` and `other`.
- `remove`: The intersection of `self` with the complement of `other` (`&!`).
- `toggle`: The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `set`: Call [`Flags::insert`] when `value` is `true` or [`Flags::remove`] when `value` is `false`.
- `clear`: Unsets all bits in the flags.
- `intersection`: The bitwise and (`&`) of the bits in `self` and `other`.
- `union`: The bitwise or (`|`) of the bits in `self` and `other`.
- `difference`: The intersection of `self` with the complement of `other` (`&!`).
- `symmetric_difference`: The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `complement`: The bitwise negation (`!`) of the bits in `self`, truncating the result.



## bitflags::traits::Primitive

*Trait*



## bitflags::traits::PublicFlags

*Trait*

A trait for referencing the `bitflags`-owned internal type
without exposing it publicly.

**Methods:**

- `Primitive`: The type of the underlying storage.
- `Internal`: The type of the internal field on the generated flags type.



