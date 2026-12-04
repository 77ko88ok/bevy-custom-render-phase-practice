**wgpu > util > device**

# Module: util::device

## Contents

**Structs**

- [`BufferInitDescriptor`](#bufferinitdescriptor) - Describes a [Buffer](crate::Buffer) when allocating.

**Traits**

- [`DeviceExt`](#deviceext) - Utility methods not meant to be in the main API.

---

## wgpu::util::device::BufferInitDescriptor

*Struct*

Describes a [Buffer](crate::Buffer) when allocating.

**Generic Parameters:**
- 'a

**Fields:**
- `label: crate::Label<'a>` - Debug label of a buffer. This will show up in graphics debuggers for easy identification.
- `contents: &'a [u8]` - Contents of a buffer on creation.
- `usage: wgt::BufferUsages` - Usages of a buffer. If the buffer is used in any way that isn't specified here, the operation

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wgpu::util::device::DeviceExt

*Trait*

Utility methods not meant to be in the main API.

**Methods:**

- `create_buffer_init`: Creates a [Buffer](crate::Buffer) with data to initialize it.
- `create_texture_with_data`: Upload an entire texture and its mipmaps from a source buffer.



