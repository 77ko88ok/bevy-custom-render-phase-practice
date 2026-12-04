**icu_normalizer > uts46**

# Module: uts46

## Contents

**Structs**

- [`Uts46Mapper`](#uts46mapper) - A mapper that knows how to performs the subsets of UTS 46 processing
- [`Uts46MapperBorrowed`](#uts46mapperborrowed) - A borrowed version of a mapper that knows how to performs the

---

## icu_normalizer::uts46::Uts46Mapper

*Struct*

A mapper that knows how to performs the subsets of UTS 46 processing
documented on the methods.

**Methods:**

- `fn as_borrowed(self: &Self) -> Uts46MapperBorrowed` - Constructs a borrowed version of this type for more efficient querying.
- `fn new() -> Uts46MapperBorrowed<'static>` - Construct with compiled data.
- `fn try_new<D>(provider: &D) -> Result<Self, DataError>` - Construct with provider.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_normalizer::uts46::Uts46MapperBorrowed

*Struct*

A borrowed version of a mapper that knows how to performs the
subsets of UTS 46 processing documented on the methods.

**Generic Parameters:**
- 'a

**Methods:**

- `fn static_to_owned(self: Self) -> Uts46Mapper` - Cheaply converts a [`Uts46MapperBorrowed<'static>`] into a [`Uts46Mapper`].
- `fn new() -> Self` - Construct with compiled data.
- `fn is_virama(self: &Self, c: char) -> bool` - Returns `true` iff the canonical combining class of `c` is 9 (Virama).
- `fn map_normalize<'delegate, I>(self: &'delegate Self, iter: I) -> impl Trait` - Returns an iterator adaptor that turns an `Iterator` over `char`
- `fn normalize_validate<'delegate, I>(self: &'delegate Self, iter: I) -> impl Trait` - Returns an iterator adaptor that turns an `Iterator` over `char`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



