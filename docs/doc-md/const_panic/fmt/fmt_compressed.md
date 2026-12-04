**const_panic > fmt > fmt_compressed**

# Module: fmt::fmt_compressed

## Contents

**Structs**

- [`PackedFmtArg`](#packedfmtarg) - A version of FmtArg which occupies less space, but needs to be unpacked to be used.

---

## const_panic::fmt::fmt_compressed::PackedFmtArg

*Struct*

A version of FmtArg which occupies less space, but needs to be unpacked to be used.

**Methods:**

- `fn unpack(self: Self) -> FmtArg` - Converts this `PackedFmtArg` back into a `FmtArg`.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



