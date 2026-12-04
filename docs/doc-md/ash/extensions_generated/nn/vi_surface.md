**ash > extensions_generated > nn > vi_surface**

# Module: extensions_generated::nn::vi_surface

## Contents

**Structs**

- [`Instance`](#instance) - VK_NN_vi_surface instance-level functions
- [`InstanceFn`](#instancefn) - Raw VK_NN_vi_surface instance-level function pointers

---

## ash::extensions_generated::nn::vi_surface::Instance

*Struct*

VK_NN_vi_surface instance-level functions

**Methods:**

- `fn new(entry: &crate::Entry, instance: &crate::Instance) -> Self`
- `fn fp(self: &Self) -> &InstanceFn`
- `fn instance(self: &Self) -> crate::vk::Instance`
- `fn create_vi_surface(self: &Self, create_info: &vk::ViSurfaceCreateInfoNN, allocation_callbacks: Option<&vk::AllocationCallbacks>) -> VkResult<vk::SurfaceKHR>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateViSurfaceNN.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::nn::vi_surface::InstanceFn

*Struct*

Raw VK_NN_vi_surface instance-level function pointers

**Fields:**
- `create_vi_surface_nn: PFN_vkCreateViSurfaceNN`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Sync, Send

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



