**read_fonts > array**

# Module: array

## Contents

**Structs**

- [`ComputedArray`](#computedarray) - An array whose items size is not known at compile time.
- [`VarLenArray`](#varlenarray) - An array of items of non-uniform length.

---

## read_fonts::array::ComputedArray

*Struct*

An array whose items size is not known at compile time.

This requires the inner type to implement [`FontReadWithArgs`] as well as
[`ComputeSize`].

At runtime, `Args` are provided which will be used to compute the size
of each item; this size is then used to compute the positions of the items
within the underlying data, from which they will be read lazily.

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn iter(self: &Self) -> impl Trait`
- `fn get(self: &Self, idx: usize) -> Result<T, ReadError>`
- `fn new(data: FontData<'a>, args: <T as >::Args) -> Result<Self, ReadError>`
- `fn len(self: &Self) -> usize` - The number of items in the array
- `fn is_empty(self: &Self) -> bool`

**Traits:** ReadArgs

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **FontReadWithArgs**
  - `fn read_with_args(data: FontData<'a>, args: &<Self as >::Args) -> Result<Self, ReadError>`



## read_fonts::array::VarLenArray

*Struct*

An array of items of non-uniform length.

Random access into this array cannot be especially efficient, since it requires
a linear scan.

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn get(self: &Self, idx: usize) -> Option<Result<T, ReadError>>` - Return the item at the provided index.
- `fn iter(self: &Self) -> impl Trait` - Return an iterator over this array's items.

**Trait Implementations:**

- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Default**
  - `fn default() -> Self`



