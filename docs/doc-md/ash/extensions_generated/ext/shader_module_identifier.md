**ash > extensions_generated > ext > shader_module_identifier**

# Module: extensions_generated::ext::shader_module_identifier

## Contents

**Structs**

- [`Device`](#device) - VK_EXT_shader_module_identifier device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_EXT_shader_module_identifier device-level function pointers

---

## ash::extensions_generated::ext::shader_module_identifier::Device

*Struct*

VK_EXT_shader_module_identifier device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::ext::shader_module_identifier::DeviceFn

*Struct*

Raw VK_EXT_shader_module_identifier device-level function pointers

**Fields:**
- `get_shader_module_identifier_ext: PFN_vkGetShaderModuleIdentifierEXT`
- `get_shader_module_create_info_identifier_ext: PFN_vkGetShaderModuleCreateInfoIdentifierEXT`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



