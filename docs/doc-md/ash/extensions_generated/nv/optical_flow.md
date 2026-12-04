**ash > extensions_generated > nv > optical_flow**

# Module: extensions_generated::nv::optical_flow

## Contents

**Structs**

- [`Device`](#device) - VK_NV_optical_flow device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_NV_optical_flow device-level function pointers
- [`Instance`](#instance) - VK_NV_optical_flow instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_NV_optical_flow instance-level function pointers

---

## ash::extensions_generated::nv::optical_flow::Device

*Struct*

VK_NV_optical_flow device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::nv::optical_flow::DeviceFn

*Struct*

Raw VK_NV_optical_flow device-level function pointers

**Fields:**
- `create_optical_flow_session_nv: PFN_vkCreateOpticalFlowSessionNV`
- `destroy_optical_flow_session_nv: PFN_vkDestroyOpticalFlowSessionNV`
- `bind_optical_flow_session_image_nv: PFN_vkBindOpticalFlowSessionImageNV`
- `cmd_optical_flow_execute_nv: PFN_vkCmdOpticalFlowExecuteNV`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::nv::optical_flow::Instance

*Struct*

VK_NV_optical_flow instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::nv::optical_flow::InstanceFn

*Struct*

Raw VK_NV_optical_flow instance-level function pointers

**Fields:**
- `get_physical_device_optical_flow_image_formats_nv: PFN_vkGetPhysicalDeviceOpticalFlowImageFormatsNV`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



