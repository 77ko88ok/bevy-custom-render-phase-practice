**linebender_resource_handle > blob**

# Module: blob

## Contents

**Structs**

- [`Blob`](#blob) - Shared data with an associated unique identifier.
- [`WeakBlob`](#weakblob) - Weak reference to a shared [blob](Blob).

---

## linebender_resource_handle::blob::Blob

*Struct*

Shared data with an associated unique identifier.

**Generic Parameters:**
- T

**Methods:**

- `fn new(data: Arc<dyn AsRef>) -> Self` - Creates a new blob from the given data and generates a unique
- `fn from_raw_parts(data: Arc<dyn AsRef>, id: u64) -> Self` - Creates a new blob from the given data and identifier.
- `fn into_raw_parts(self: Self) -> (Arc<dyn AsRef>, u64)` - Consumes self and returns the inner components of the blob.
- `fn len(self: &Self) -> usize` - Returns the length of the data.
- `fn is_empty(self: &Self) -> bool` - Returns true if the blob is empty.
- `fn data(self: &Self) -> &[T]` - Returns a reference to the underlying data.
- `fn id(self: &Self) -> u64` - Returns the unique identifier associated with the data.
- `fn strong_count(self: &Self) -> usize` - Returns the number of existing strong pointers to this blob.
- `fn downgrade(self: &Self) -> WeakBlob<T>` - Downgrades the shared blob to a weak reference.

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[T]`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(vec: Vec<T>) -> Self`



## linebender_resource_handle::blob::WeakBlob

*Struct*

Weak reference to a shared [blob](Blob).

**Generic Parameters:**
- T

**Methods:**

- `fn id(self: &Self) -> u64` - Returns the unique identifier associated with the data.
- `fn upgrade(self: &Self) -> Option<Blob<T>>` - Upgrades the weak reference. Returns `None` if the inner value has been

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



