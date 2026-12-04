**wgpu_hal > dynamic > adapter**

# Module: dynamic::adapter

## Contents

**Structs**

- [`DynOpenDevice`](#dynopendevice)

**Traits**

- [`DynAdapter`](#dynadapter)

---

## wgpu_hal::dynamic::adapter::DynAdapter

*Trait*

**Methods:**

- `open`
- `texture_format_capabilities`
- `surface_capabilities`
- `surface_display_hdr_info`
- `get_presentation_timestamp`
- `get_ordered_buffer_usages`
- `get_ordered_texture_usages`



## wgpu_hal::dynamic::adapter::DynOpenDevice

*Struct*

**Fields:**
- `device: alloc::boxed::Box<dyn DynDevice>`
- `queue: alloc::boxed::Box<dyn DynQueue>`

**Trait Implementations:**

- **From**
  - `fn from(open_device: OpenDevice<A>) -> Self`



