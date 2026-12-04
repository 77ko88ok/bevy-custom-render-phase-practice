**wgpu_hal > dynamic > instance**

# Module: dynamic::instance

## Contents

**Structs**

- [`DynExposedAdapter`](#dynexposedadapter)

**Traits**

- [`DynInstance`](#dyninstance)

---

## wgpu_hal::dynamic::instance::DynExposedAdapter

*Struct*

**Fields:**
- `adapter: alloc::boxed::Box<dyn DynAdapter>`
- `info: wgt::AdapterInfo`
- `features: wgt::Features`
- `capabilities: crate::Capabilities`

**Methods:**

- `fn backend(self: &Self) -> wgt::Backend` - Returns the backend this adapter is using.

**Trait Implementations:**

- **From**
  - `fn from(exposed_adapter: ExposedAdapter<A>) -> Self`



## wgpu_hal::dynamic::instance::DynInstance

*Trait*

**Methods:**

- `create_surface`
- `enumerate_adapters`



