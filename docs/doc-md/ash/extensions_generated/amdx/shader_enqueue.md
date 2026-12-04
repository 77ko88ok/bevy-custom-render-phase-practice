**ash > extensions_generated > amdx > shader_enqueue**

# Module: extensions_generated::amdx::shader_enqueue

## Contents

**Structs**

- [`Device`](#device) - VK_AMDX_shader_enqueue device-level functions
- [`DeviceFn`](#devicefn) - Raw VK_AMDX_shader_enqueue device-level function pointers

---

## ash::extensions_generated::amdx::shader_enqueue::Device

*Struct*

VK_AMDX_shader_enqueue device-level functions

**Methods:**

- `fn new(instance: &crate::Instance, device: &crate::Device) -> Self`
- `fn fp(self: &Self) -> &DeviceFn`
- `fn device(self: &Self) -> crate::vk::Device`
- `fn create_execution_graph_pipelines(self: &Self, pipeline_cache: vk::PipelineCache, create_infos: &[vk::ExecutionGraphPipelineCreateInfoAMDX], allocation_callbacks: Option<&vk::AllocationCallbacks>) -> Result<Vec<vk::Pipeline>, (Vec<vk::Pipeline>, vk::Result)>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCreateExecutionGraphPipelinesAMDX.html>
- `fn get_execution_graph_pipeline_scratch_size(self: &Self, execution_graph: vk::Pipeline, size_info: & mut vk::ExecutionGraphPipelineScratchSizeAMDX) -> VkResult<()>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetExecutionGraphPipelineScratchSizeAMDX.html>
- `fn get_execution_graph_pipeline_node_index(self: &Self, execution_graph: vk::Pipeline, node_info: &vk::PipelineShaderStageNodeCreateInfoAMDX) -> VkResult<u32>` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkGetExecutionGraphPipelineNodeIndexAMDX.html>
- `fn cmd_initialize_graph_scratch_memory(self: &Self, command_buffer: vk::CommandBuffer, scratch: vk::DeviceAddress)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdInitializeGraphScratchMemoryAMDX.html>
- `fn cmd_dispatch_graph(self: &Self, command_buffer: vk::CommandBuffer, scratch: vk::DeviceAddress, count_info: &vk::DispatchGraphCountInfoAMDX)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDispatchGraphAMDX.html>
- `fn cmd_dispatch_graph_indirect(self: &Self, command_buffer: vk::CommandBuffer, scratch: vk::DeviceAddress, count_info: &vk::DispatchGraphCountInfoAMDX)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDispatchGraphIndirectAMDX.html>
- `fn cmd_dispatch_graph_indirect_count(self: &Self, command_buffer: vk::CommandBuffer, scratch: vk::DeviceAddress, count_info: vk::DeviceAddress)` - <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/vkCmdDispatchGraphIndirectCountAMDX.html>

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## ash::extensions_generated::amdx::shader_enqueue::DeviceFn

*Struct*

Raw VK_AMDX_shader_enqueue device-level function pointers

**Fields:**
- `create_execution_graph_pipelines_amdx: PFN_vkCreateExecutionGraphPipelinesAMDX`
- `get_execution_graph_pipeline_scratch_size_amdx: PFN_vkGetExecutionGraphPipelineScratchSizeAMDX`
- `get_execution_graph_pipeline_node_index_amdx: PFN_vkGetExecutionGraphPipelineNodeIndexAMDX`
- `cmd_initialize_graph_scratch_memory_amdx: PFN_vkCmdInitializeGraphScratchMemoryAMDX`
- `cmd_dispatch_graph_amdx: PFN_vkCmdDispatchGraphAMDX`
- `cmd_dispatch_graph_indirect_amdx: PFN_vkCmdDispatchGraphIndirectAMDX`
- `cmd_dispatch_graph_indirect_count_amdx: PFN_vkCmdDispatchGraphIndirectCountAMDX`

**Methods:**

- `fn load<F>(f: F) -> Self`

**Traits:** Send, Sync

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



