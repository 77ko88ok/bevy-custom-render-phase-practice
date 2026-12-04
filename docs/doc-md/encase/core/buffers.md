**encase > core > buffers**

# Module: core::buffers

## Contents

**Structs**

- [`DynamicStorageBuffer`](#dynamicstoragebuffer) - Dynamic storage buffer wrapper facilitating RW operations
- [`DynamicUniformBuffer`](#dynamicuniformbuffer) - Dynamic uniform buffer wrapper facilitating RW operations
- [`StorageBuffer`](#storagebuffer) - Storage buffer wrapper facilitating RW operations
- [`UniformBuffer`](#uniformbuffer) - Uniform buffer wrapper facilitating RW operations

---

## encase::core::buffers::DynamicStorageBuffer

*Struct*

Dynamic storage buffer wrapper facilitating RW operations

**Generic Parameters:**
- B

**Methods:**

- `fn write<T>(self: & mut Self, value: &T) -> Result<u64>`
- `fn read<T>(self: & mut Self, value: & mut T) -> Result<()>`
- `fn create<T>(self: & mut Self) -> Result<T>`
- `fn new(buffer: B) -> Self` - Creates a new dynamic storage buffer wrapper with an alignment of 256
- `fn new_with_alignment(buffer: B, alignment: u64) -> Self` - Creates a new dynamic storage buffer wrapper with a given alignment.
- `fn set_offset(self: & mut Self, offset: u64)`
- `fn into_inner(self: Self) -> B`

**Trait Implementations:**

- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut B`
- **From**
  - `fn from(buffer: B) -> Self`
- **AsRef**
  - `fn as_ref(self: &Self) -> &B`



## encase::core::buffers::DynamicUniformBuffer

*Struct*

Dynamic uniform buffer wrapper facilitating RW operations

**Generic Parameters:**
- B

**Methods:**

- `fn read<T>(self: & mut Self, value: & mut T) -> Result<()>`
- `fn create<T>(self: & mut Self) -> Result<T>`
- `fn new(buffer: B) -> Self` - Creates a new dynamic uniform buffer wrapper with an alignment of 256
- `fn new_with_alignment(buffer: B, alignment: u64) -> Self` - Creates a new dynamic uniform buffer wrapper with a given alignment.
- `fn set_offset(self: & mut Self, offset: u64)`
- `fn into_inner(self: Self) -> B`
- `fn write<T>(self: & mut Self, value: &T) -> Result<u64>`

**Trait Implementations:**

- **AsRef**
  - `fn as_ref(self: &Self) -> &B`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut B`
- **From**
  - `fn from(buffer: B) -> Self`



## encase::core::buffers::StorageBuffer

*Struct*

Storage buffer wrapper facilitating RW operations

**Generic Parameters:**
- B

**Methods:**

- `fn read<T>(self: &Self, value: & mut T) -> Result<()>`
- `fn create<T>(self: &Self) -> Result<T>`
- `fn write<T>(self: & mut Self, value: &T) -> Result<()>`
- `fn new(buffer: B) -> Self`
- `fn into_inner(self: Self) -> B`
- `fn content_of<T, U>(item: &T) -> Result<U>`

**Trait Implementations:**

- **AsRef**
  - `fn as_ref(self: &Self) -> &B`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut B`
- **From**
  - `fn from(buffer: B) -> Self`



## encase::core::buffers::UniformBuffer

*Struct*

Uniform buffer wrapper facilitating RW operations

**Generic Parameters:**
- B

**Methods:**

- `fn write<T>(self: & mut Self, value: &T) -> Result<()>`
- `fn read<T>(self: &Self, value: & mut T) -> Result<()>`
- `fn create<T>(self: &Self) -> Result<T>`
- `fn new(buffer: B) -> Self`
- `fn into_inner(self: Self) -> B`
- `fn content_of<T, U>(item: &T) -> Result<U>`

**Trait Implementations:**

- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut B`
- **From**
  - `fn from(buffer: B) -> Self`
- **AsRef**
  - `fn as_ref(self: &Self) -> &B`



