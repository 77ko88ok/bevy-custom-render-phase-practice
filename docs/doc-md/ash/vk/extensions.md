**ash > vk > extensions**

# Module: vk::extensions

## Contents

**Constants**

- [`AMDX_SHADER_ENQUEUE_NAME`](#amdx_shader_enqueue_name)
- [`AMDX_SHADER_ENQUEUE_SPEC_VERSION`](#amdx_shader_enqueue_spec_version)
- [`AMD_BUFFER_MARKER_NAME`](#amd_buffer_marker_name)
- [`AMD_BUFFER_MARKER_SPEC_VERSION`](#amd_buffer_marker_spec_version)
- [`AMD_DEVICE_COHERENT_MEMORY_NAME`](#amd_device_coherent_memory_name)
- [`AMD_DEVICE_COHERENT_MEMORY_SPEC_VERSION`](#amd_device_coherent_memory_spec_version)
- [`AMD_DISPLAY_NATIVE_HDR_NAME`](#amd_display_native_hdr_name)
- [`AMD_DISPLAY_NATIVE_HDR_SPEC_VERSION`](#amd_display_native_hdr_spec_version)
- [`AMD_DRAW_INDIRECT_COUNT_NAME`](#amd_draw_indirect_count_name)
- [`AMD_DRAW_INDIRECT_COUNT_SPEC_VERSION`](#amd_draw_indirect_count_spec_version)
- [`AMD_GCN_SHADER_NAME`](#amd_gcn_shader_name)
- [`AMD_GCN_SHADER_SPEC_VERSION`](#amd_gcn_shader_spec_version)
- [`AMD_GPU_SHADER_HALF_FLOAT_NAME`](#amd_gpu_shader_half_float_name)
- [`AMD_GPU_SHADER_HALF_FLOAT_SPEC_VERSION`](#amd_gpu_shader_half_float_spec_version)
- [`AMD_GPU_SHADER_INT16_NAME`](#amd_gpu_shader_int16_name)
- [`AMD_GPU_SHADER_INT16_SPEC_VERSION`](#amd_gpu_shader_int16_spec_version)
- [`AMD_MEMORY_OVERALLOCATION_BEHAVIOR_NAME`](#amd_memory_overallocation_behavior_name)
- [`AMD_MEMORY_OVERALLOCATION_BEHAVIOR_SPEC_VERSION`](#amd_memory_overallocation_behavior_spec_version)
- [`AMD_MIXED_ATTACHMENT_SAMPLES_NAME`](#amd_mixed_attachment_samples_name)
- [`AMD_MIXED_ATTACHMENT_SAMPLES_SPEC_VERSION`](#amd_mixed_attachment_samples_spec_version)
- [`AMD_NEGATIVE_VIEWPORT_HEIGHT_NAME`](#amd_negative_viewport_height_name)
- [`AMD_NEGATIVE_VIEWPORT_HEIGHT_SPEC_VERSION`](#amd_negative_viewport_height_spec_version)
- [`AMD_PIPELINE_COMPILER_CONTROL_NAME`](#amd_pipeline_compiler_control_name)
- [`AMD_PIPELINE_COMPILER_CONTROL_SPEC_VERSION`](#amd_pipeline_compiler_control_spec_version)
- [`AMD_RASTERIZATION_ORDER_NAME`](#amd_rasterization_order_name)
- [`AMD_RASTERIZATION_ORDER_SPEC_VERSION`](#amd_rasterization_order_spec_version)
- [`AMD_SHADER_BALLOT_NAME`](#amd_shader_ballot_name)
- [`AMD_SHADER_BALLOT_SPEC_VERSION`](#amd_shader_ballot_spec_version)
- [`AMD_SHADER_CORE_PROPERTIES2_NAME`](#amd_shader_core_properties2_name)
- [`AMD_SHADER_CORE_PROPERTIES2_SPEC_VERSION`](#amd_shader_core_properties2_spec_version)
- [`AMD_SHADER_CORE_PROPERTIES_NAME`](#amd_shader_core_properties_name)
- [`AMD_SHADER_CORE_PROPERTIES_SPEC_VERSION`](#amd_shader_core_properties_spec_version)
- [`AMD_SHADER_EARLY_AND_LATE_FRAGMENT_TESTS_NAME`](#amd_shader_early_and_late_fragment_tests_name)
- [`AMD_SHADER_EARLY_AND_LATE_FRAGMENT_TESTS_SPEC_VERSION`](#amd_shader_early_and_late_fragment_tests_spec_version)
- [`AMD_SHADER_EXPLICIT_VERTEX_PARAMETER_NAME`](#amd_shader_explicit_vertex_parameter_name)
- [`AMD_SHADER_EXPLICIT_VERTEX_PARAMETER_SPEC_VERSION`](#amd_shader_explicit_vertex_parameter_spec_version)
- [`AMD_SHADER_FRAGMENT_MASK_NAME`](#amd_shader_fragment_mask_name)
- [`AMD_SHADER_FRAGMENT_MASK_SPEC_VERSION`](#amd_shader_fragment_mask_spec_version)
- [`AMD_SHADER_IMAGE_LOAD_STORE_LOD_NAME`](#amd_shader_image_load_store_lod_name)
- [`AMD_SHADER_IMAGE_LOAD_STORE_LOD_SPEC_VERSION`](#amd_shader_image_load_store_lod_spec_version)
- [`AMD_SHADER_INFO_NAME`](#amd_shader_info_name)
- [`AMD_SHADER_INFO_SPEC_VERSION`](#amd_shader_info_spec_version)
- [`AMD_SHADER_TRINARY_MINMAX_NAME`](#amd_shader_trinary_minmax_name)
- [`AMD_SHADER_TRINARY_MINMAX_SPEC_VERSION`](#amd_shader_trinary_minmax_spec_version)
- [`AMD_TEXTURE_GATHER_BIAS_LOD_NAME`](#amd_texture_gather_bias_lod_name)
- [`AMD_TEXTURE_GATHER_BIAS_LOD_SPEC_VERSION`](#amd_texture_gather_bias_lod_spec_version)
- [`ANDROID_EXTERNAL_FORMAT_RESOLVE_NAME`](#android_external_format_resolve_name)
- [`ANDROID_EXTERNAL_FORMAT_RESOLVE_SPEC_VERSION`](#android_external_format_resolve_spec_version)
- [`ANDROID_EXTERNAL_MEMORY_ANDROID_HARDWARE_BUFFER_NAME`](#android_external_memory_android_hardware_buffer_name)
- [`ANDROID_EXTERNAL_MEMORY_ANDROID_HARDWARE_BUFFER_SPEC_VERSION`](#android_external_memory_android_hardware_buffer_spec_version)
- [`ANDROID_NATIVE_BUFFER_NAME`](#android_native_buffer_name)
- [`ANDROID_NATIVE_BUFFER_SPEC_VERSION`](#android_native_buffer_spec_version)
- [`ARM_RASTERIZATION_ORDER_ATTACHMENT_ACCESS_NAME`](#arm_rasterization_order_attachment_access_name)
- [`ARM_RASTERIZATION_ORDER_ATTACHMENT_ACCESS_SPEC_VERSION`](#arm_rasterization_order_attachment_access_spec_version)
- [`ARM_RENDER_PASS_STRIPED_NAME`](#arm_render_pass_striped_name)
- [`ARM_RENDER_PASS_STRIPED_SPEC_VERSION`](#arm_render_pass_striped_spec_version)
- [`ARM_SCHEDULING_CONTROLS_NAME`](#arm_scheduling_controls_name)
- [`ARM_SCHEDULING_CONTROLS_SPEC_VERSION`](#arm_scheduling_controls_spec_version)
- [`ARM_SHADER_CORE_BUILTINS_NAME`](#arm_shader_core_builtins_name)
- [`ARM_SHADER_CORE_BUILTINS_SPEC_VERSION`](#arm_shader_core_builtins_spec_version)
- [`ARM_SHADER_CORE_PROPERTIES_NAME`](#arm_shader_core_properties_name)
- [`ARM_SHADER_CORE_PROPERTIES_SPEC_VERSION`](#arm_shader_core_properties_spec_version)
- [`EXT_4444_FORMATS_NAME`](#ext_4444_formats_name)
- [`EXT_4444_FORMATS_SPEC_VERSION`](#ext_4444_formats_spec_version)
- [`EXT_ACQUIRE_DRM_DISPLAY_NAME`](#ext_acquire_drm_display_name)
- [`EXT_ACQUIRE_DRM_DISPLAY_SPEC_VERSION`](#ext_acquire_drm_display_spec_version)
- [`EXT_ACQUIRE_XLIB_DISPLAY_NAME`](#ext_acquire_xlib_display_name)
- [`EXT_ACQUIRE_XLIB_DISPLAY_SPEC_VERSION`](#ext_acquire_xlib_display_spec_version)
- [`EXT_ASTC_DECODE_MODE_NAME`](#ext_astc_decode_mode_name)
- [`EXT_ASTC_DECODE_MODE_SPEC_VERSION`](#ext_astc_decode_mode_spec_version)
- [`EXT_ATTACHMENT_FEEDBACK_LOOP_DYNAMIC_STATE_NAME`](#ext_attachment_feedback_loop_dynamic_state_name)
- [`EXT_ATTACHMENT_FEEDBACK_LOOP_DYNAMIC_STATE_SPEC_VERSION`](#ext_attachment_feedback_loop_dynamic_state_spec_version)
- [`EXT_ATTACHMENT_FEEDBACK_LOOP_LAYOUT_NAME`](#ext_attachment_feedback_loop_layout_name)
- [`EXT_ATTACHMENT_FEEDBACK_LOOP_LAYOUT_SPEC_VERSION`](#ext_attachment_feedback_loop_layout_spec_version)
- [`EXT_BLEND_OPERATION_ADVANCED_NAME`](#ext_blend_operation_advanced_name)
- [`EXT_BLEND_OPERATION_ADVANCED_SPEC_VERSION`](#ext_blend_operation_advanced_spec_version)
- [`EXT_BORDER_COLOR_SWIZZLE_NAME`](#ext_border_color_swizzle_name)
- [`EXT_BORDER_COLOR_SWIZZLE_SPEC_VERSION`](#ext_border_color_swizzle_spec_version)
- [`EXT_BUFFER_DEVICE_ADDRESS_NAME`](#ext_buffer_device_address_name)
- [`EXT_BUFFER_DEVICE_ADDRESS_SPEC_VERSION`](#ext_buffer_device_address_spec_version)
- [`EXT_CALIBRATED_TIMESTAMPS_NAME`](#ext_calibrated_timestamps_name)
- [`EXT_CALIBRATED_TIMESTAMPS_SPEC_VERSION`](#ext_calibrated_timestamps_spec_version)
- [`EXT_COLOR_WRITE_ENABLE_NAME`](#ext_color_write_enable_name)
- [`EXT_COLOR_WRITE_ENABLE_SPEC_VERSION`](#ext_color_write_enable_spec_version)
- [`EXT_CONDITIONAL_RENDERING_NAME`](#ext_conditional_rendering_name)
- [`EXT_CONDITIONAL_RENDERING_SPEC_VERSION`](#ext_conditional_rendering_spec_version)
- [`EXT_CONSERVATIVE_RASTERIZATION_NAME`](#ext_conservative_rasterization_name)
- [`EXT_CONSERVATIVE_RASTERIZATION_SPEC_VERSION`](#ext_conservative_rasterization_spec_version)
- [`EXT_CUSTOM_BORDER_COLOR_NAME`](#ext_custom_border_color_name)
- [`EXT_CUSTOM_BORDER_COLOR_SPEC_VERSION`](#ext_custom_border_color_spec_version)
- [`EXT_DEBUG_MARKER_NAME`](#ext_debug_marker_name)
- [`EXT_DEBUG_MARKER_SPEC_VERSION`](#ext_debug_marker_spec_version)
- [`EXT_DEBUG_REPORT_NAME`](#ext_debug_report_name)
- [`EXT_DEBUG_REPORT_SPEC_VERSION`](#ext_debug_report_spec_version)
- [`EXT_DEBUG_UTILS_NAME`](#ext_debug_utils_name)
- [`EXT_DEBUG_UTILS_SPEC_VERSION`](#ext_debug_utils_spec_version)
- [`EXT_DEPTH_BIAS_CONTROL_NAME`](#ext_depth_bias_control_name)
- [`EXT_DEPTH_BIAS_CONTROL_SPEC_VERSION`](#ext_depth_bias_control_spec_version)
- [`EXT_DEPTH_CLAMP_ZERO_ONE_NAME`](#ext_depth_clamp_zero_one_name)
- [`EXT_DEPTH_CLAMP_ZERO_ONE_SPEC_VERSION`](#ext_depth_clamp_zero_one_spec_version)
- [`EXT_DEPTH_CLIP_CONTROL_NAME`](#ext_depth_clip_control_name)
- [`EXT_DEPTH_CLIP_CONTROL_SPEC_VERSION`](#ext_depth_clip_control_spec_version)
- [`EXT_DEPTH_CLIP_ENABLE_NAME`](#ext_depth_clip_enable_name)
- [`EXT_DEPTH_CLIP_ENABLE_SPEC_VERSION`](#ext_depth_clip_enable_spec_version)
- [`EXT_DEPTH_RANGE_UNRESTRICTED_NAME`](#ext_depth_range_unrestricted_name)
- [`EXT_DEPTH_RANGE_UNRESTRICTED_SPEC_VERSION`](#ext_depth_range_unrestricted_spec_version)
- [`EXT_DESCRIPTOR_BUFFER_NAME`](#ext_descriptor_buffer_name)
- [`EXT_DESCRIPTOR_BUFFER_SPEC_VERSION`](#ext_descriptor_buffer_spec_version)
- [`EXT_DESCRIPTOR_INDEXING_NAME`](#ext_descriptor_indexing_name)
- [`EXT_DESCRIPTOR_INDEXING_SPEC_VERSION`](#ext_descriptor_indexing_spec_version)
- [`EXT_DEVICE_ADDRESS_BINDING_REPORT_NAME`](#ext_device_address_binding_report_name)
- [`EXT_DEVICE_ADDRESS_BINDING_REPORT_SPEC_VERSION`](#ext_device_address_binding_report_spec_version)
- [`EXT_DEVICE_FAULT_NAME`](#ext_device_fault_name)
- [`EXT_DEVICE_FAULT_SPEC_VERSION`](#ext_device_fault_spec_version)
- [`EXT_DEVICE_MEMORY_REPORT_NAME`](#ext_device_memory_report_name)
- [`EXT_DEVICE_MEMORY_REPORT_SPEC_VERSION`](#ext_device_memory_report_spec_version)
- [`EXT_DIRECTFB_SURFACE_NAME`](#ext_directfb_surface_name)
- [`EXT_DIRECTFB_SURFACE_SPEC_VERSION`](#ext_directfb_surface_spec_version)
- [`EXT_DIRECT_MODE_DISPLAY_NAME`](#ext_direct_mode_display_name)
- [`EXT_DIRECT_MODE_DISPLAY_SPEC_VERSION`](#ext_direct_mode_display_spec_version)
- [`EXT_DISCARD_RECTANGLES_NAME`](#ext_discard_rectangles_name)
- [`EXT_DISCARD_RECTANGLES_SPEC_VERSION`](#ext_discard_rectangles_spec_version)
- [`EXT_DISPLAY_CONTROL_NAME`](#ext_display_control_name)
- [`EXT_DISPLAY_CONTROL_SPEC_VERSION`](#ext_display_control_spec_version)
- [`EXT_DISPLAY_SURFACE_COUNTER_NAME`](#ext_display_surface_counter_name)
- [`EXT_DISPLAY_SURFACE_COUNTER_SPEC_VERSION`](#ext_display_surface_counter_spec_version)
- [`EXT_DYNAMIC_RENDERING_UNUSED_ATTACHMENTS_NAME`](#ext_dynamic_rendering_unused_attachments_name)
- [`EXT_DYNAMIC_RENDERING_UNUSED_ATTACHMENTS_SPEC_VERSION`](#ext_dynamic_rendering_unused_attachments_spec_version)
- [`EXT_EXTENDED_DYNAMIC_STATE2_NAME`](#ext_extended_dynamic_state2_name)
- [`EXT_EXTENDED_DYNAMIC_STATE2_SPEC_VERSION`](#ext_extended_dynamic_state2_spec_version)
- [`EXT_EXTENDED_DYNAMIC_STATE3_NAME`](#ext_extended_dynamic_state3_name)
- [`EXT_EXTENDED_DYNAMIC_STATE3_SPEC_VERSION`](#ext_extended_dynamic_state3_spec_version)
- [`EXT_EXTENDED_DYNAMIC_STATE_NAME`](#ext_extended_dynamic_state_name)
- [`EXT_EXTENDED_DYNAMIC_STATE_SPEC_VERSION`](#ext_extended_dynamic_state_spec_version)
- [`EXT_EXTERNAL_MEMORY_ACQUIRE_UNMODIFIED_NAME`](#ext_external_memory_acquire_unmodified_name)
- [`EXT_EXTERNAL_MEMORY_ACQUIRE_UNMODIFIED_SPEC_VERSION`](#ext_external_memory_acquire_unmodified_spec_version)
- [`EXT_EXTERNAL_MEMORY_DMA_BUF_NAME`](#ext_external_memory_dma_buf_name)
- [`EXT_EXTERNAL_MEMORY_DMA_BUF_SPEC_VERSION`](#ext_external_memory_dma_buf_spec_version)
- [`EXT_EXTERNAL_MEMORY_HOST_NAME`](#ext_external_memory_host_name)
- [`EXT_EXTERNAL_MEMORY_HOST_SPEC_VERSION`](#ext_external_memory_host_spec_version)
- [`EXT_FILTER_CUBIC_NAME`](#ext_filter_cubic_name)
- [`EXT_FILTER_CUBIC_SPEC_VERSION`](#ext_filter_cubic_spec_version)
- [`EXT_FRAGMENT_DENSITY_MAP2_NAME`](#ext_fragment_density_map2_name)
- [`EXT_FRAGMENT_DENSITY_MAP2_SPEC_VERSION`](#ext_fragment_density_map2_spec_version)
- [`EXT_FRAGMENT_DENSITY_MAP_NAME`](#ext_fragment_density_map_name)
- [`EXT_FRAGMENT_DENSITY_MAP_SPEC_VERSION`](#ext_fragment_density_map_spec_version)
- [`EXT_FRAGMENT_SHADER_INTERLOCK_NAME`](#ext_fragment_shader_interlock_name)
- [`EXT_FRAGMENT_SHADER_INTERLOCK_SPEC_VERSION`](#ext_fragment_shader_interlock_spec_version)
- [`EXT_FRAME_BOUNDARY_NAME`](#ext_frame_boundary_name)
- [`EXT_FRAME_BOUNDARY_SPEC_VERSION`](#ext_frame_boundary_spec_version)
- [`EXT_FULL_SCREEN_EXCLUSIVE_NAME`](#ext_full_screen_exclusive_name)
- [`EXT_FULL_SCREEN_EXCLUSIVE_SPEC_VERSION`](#ext_full_screen_exclusive_spec_version)
- [`EXT_GLOBAL_PRIORITY_NAME`](#ext_global_priority_name)
- [`EXT_GLOBAL_PRIORITY_QUERY_NAME`](#ext_global_priority_query_name)
- [`EXT_GLOBAL_PRIORITY_QUERY_SPEC_VERSION`](#ext_global_priority_query_spec_version)
- [`EXT_GLOBAL_PRIORITY_SPEC_VERSION`](#ext_global_priority_spec_version)
- [`EXT_GRAPHICS_PIPELINE_LIBRARY_NAME`](#ext_graphics_pipeline_library_name)
- [`EXT_GRAPHICS_PIPELINE_LIBRARY_SPEC_VERSION`](#ext_graphics_pipeline_library_spec_version)
- [`EXT_HDR_METADATA_NAME`](#ext_hdr_metadata_name)
- [`EXT_HDR_METADATA_SPEC_VERSION`](#ext_hdr_metadata_spec_version)
- [`EXT_HEADLESS_SURFACE_NAME`](#ext_headless_surface_name)
- [`EXT_HEADLESS_SURFACE_SPEC_VERSION`](#ext_headless_surface_spec_version)
- [`EXT_HOST_IMAGE_COPY_NAME`](#ext_host_image_copy_name)
- [`EXT_HOST_IMAGE_COPY_SPEC_VERSION`](#ext_host_image_copy_spec_version)
- [`EXT_HOST_QUERY_RESET_NAME`](#ext_host_query_reset_name)
- [`EXT_HOST_QUERY_RESET_SPEC_VERSION`](#ext_host_query_reset_spec_version)
- [`EXT_IMAGE_2D_VIEW_OF_3D_NAME`](#ext_image_2d_view_of_3d_name)
- [`EXT_IMAGE_2D_VIEW_OF_3D_SPEC_VERSION`](#ext_image_2d_view_of_3d_spec_version)
- [`EXT_IMAGE_COMPRESSION_CONTROL_NAME`](#ext_image_compression_control_name)
- [`EXT_IMAGE_COMPRESSION_CONTROL_SPEC_VERSION`](#ext_image_compression_control_spec_version)
- [`EXT_IMAGE_COMPRESSION_CONTROL_SWAPCHAIN_NAME`](#ext_image_compression_control_swapchain_name)
- [`EXT_IMAGE_COMPRESSION_CONTROL_SWAPCHAIN_SPEC_VERSION`](#ext_image_compression_control_swapchain_spec_version)
- [`EXT_IMAGE_DRM_FORMAT_MODIFIER_NAME`](#ext_image_drm_format_modifier_name)
- [`EXT_IMAGE_DRM_FORMAT_MODIFIER_SPEC_VERSION`](#ext_image_drm_format_modifier_spec_version)
- [`EXT_IMAGE_ROBUSTNESS_NAME`](#ext_image_robustness_name)
- [`EXT_IMAGE_ROBUSTNESS_SPEC_VERSION`](#ext_image_robustness_spec_version)
- [`EXT_IMAGE_SLICED_VIEW_OF_3D_NAME`](#ext_image_sliced_view_of_3d_name)
- [`EXT_IMAGE_SLICED_VIEW_OF_3D_SPEC_VERSION`](#ext_image_sliced_view_of_3d_spec_version)
- [`EXT_IMAGE_VIEW_MIN_LOD_NAME`](#ext_image_view_min_lod_name)
- [`EXT_IMAGE_VIEW_MIN_LOD_SPEC_VERSION`](#ext_image_view_min_lod_spec_version)
- [`EXT_INDEX_TYPE_UINT8_NAME`](#ext_index_type_uint8_name)
- [`EXT_INDEX_TYPE_UINT8_SPEC_VERSION`](#ext_index_type_uint8_spec_version)
- [`EXT_INLINE_UNIFORM_BLOCK_NAME`](#ext_inline_uniform_block_name)
- [`EXT_INLINE_UNIFORM_BLOCK_SPEC_VERSION`](#ext_inline_uniform_block_spec_version)
- [`EXT_LAYER_SETTINGS_NAME`](#ext_layer_settings_name)
- [`EXT_LAYER_SETTINGS_SPEC_VERSION`](#ext_layer_settings_spec_version)
- [`EXT_LEGACY_DITHERING_NAME`](#ext_legacy_dithering_name)
- [`EXT_LEGACY_DITHERING_SPEC_VERSION`](#ext_legacy_dithering_spec_version)
- [`EXT_LINE_RASTERIZATION_NAME`](#ext_line_rasterization_name)
- [`EXT_LINE_RASTERIZATION_SPEC_VERSION`](#ext_line_rasterization_spec_version)
- [`EXT_LOAD_STORE_OP_NONE_NAME`](#ext_load_store_op_none_name)
- [`EXT_LOAD_STORE_OP_NONE_SPEC_VERSION`](#ext_load_store_op_none_spec_version)
- [`EXT_MAP_MEMORY_PLACED_NAME`](#ext_map_memory_placed_name)
- [`EXT_MAP_MEMORY_PLACED_SPEC_VERSION`](#ext_map_memory_placed_spec_version)
- [`EXT_MEMORY_BUDGET_NAME`](#ext_memory_budget_name)
- [`EXT_MEMORY_BUDGET_SPEC_VERSION`](#ext_memory_budget_spec_version)
- [`EXT_MEMORY_PRIORITY_NAME`](#ext_memory_priority_name)
- [`EXT_MEMORY_PRIORITY_SPEC_VERSION`](#ext_memory_priority_spec_version)
- [`EXT_MESH_SHADER_NAME`](#ext_mesh_shader_name)
- [`EXT_MESH_SHADER_SPEC_VERSION`](#ext_mesh_shader_spec_version)
- [`EXT_METAL_OBJECTS_NAME`](#ext_metal_objects_name)
- [`EXT_METAL_OBJECTS_SPEC_VERSION`](#ext_metal_objects_spec_version)
- [`EXT_METAL_SURFACE_NAME`](#ext_metal_surface_name)
- [`EXT_METAL_SURFACE_SPEC_VERSION`](#ext_metal_surface_spec_version)
- [`EXT_MULTISAMPLED_RENDER_TO_SINGLE_SAMPLED_NAME`](#ext_multisampled_render_to_single_sampled_name)
- [`EXT_MULTISAMPLED_RENDER_TO_SINGLE_SAMPLED_SPEC_VERSION`](#ext_multisampled_render_to_single_sampled_spec_version)
- [`EXT_MULTI_DRAW_NAME`](#ext_multi_draw_name)
- [`EXT_MULTI_DRAW_SPEC_VERSION`](#ext_multi_draw_spec_version)
- [`EXT_MUTABLE_DESCRIPTOR_TYPE_NAME`](#ext_mutable_descriptor_type_name)
- [`EXT_MUTABLE_DESCRIPTOR_TYPE_SPEC_VERSION`](#ext_mutable_descriptor_type_spec_version)
- [`EXT_NESTED_COMMAND_BUFFER_NAME`](#ext_nested_command_buffer_name)
- [`EXT_NESTED_COMMAND_BUFFER_SPEC_VERSION`](#ext_nested_command_buffer_spec_version)
- [`EXT_NON_SEAMLESS_CUBE_MAP_NAME`](#ext_non_seamless_cube_map_name)
- [`EXT_NON_SEAMLESS_CUBE_MAP_SPEC_VERSION`](#ext_non_seamless_cube_map_spec_version)
- [`EXT_OPACITY_MICROMAP_NAME`](#ext_opacity_micromap_name)
- [`EXT_OPACITY_MICROMAP_SPEC_VERSION`](#ext_opacity_micromap_spec_version)
- [`EXT_PAGEABLE_DEVICE_LOCAL_MEMORY_NAME`](#ext_pageable_device_local_memory_name)
- [`EXT_PAGEABLE_DEVICE_LOCAL_MEMORY_SPEC_VERSION`](#ext_pageable_device_local_memory_spec_version)
- [`EXT_PCI_BUS_INFO_NAME`](#ext_pci_bus_info_name)
- [`EXT_PCI_BUS_INFO_SPEC_VERSION`](#ext_pci_bus_info_spec_version)
- [`EXT_PHYSICAL_DEVICE_DRM_NAME`](#ext_physical_device_drm_name)
- [`EXT_PHYSICAL_DEVICE_DRM_SPEC_VERSION`](#ext_physical_device_drm_spec_version)
- [`EXT_PIPELINE_CREATION_CACHE_CONTROL_NAME`](#ext_pipeline_creation_cache_control_name)
- [`EXT_PIPELINE_CREATION_CACHE_CONTROL_SPEC_VERSION`](#ext_pipeline_creation_cache_control_spec_version)
- [`EXT_PIPELINE_CREATION_FEEDBACK_NAME`](#ext_pipeline_creation_feedback_name)
- [`EXT_PIPELINE_CREATION_FEEDBACK_SPEC_VERSION`](#ext_pipeline_creation_feedback_spec_version)
- [`EXT_PIPELINE_LIBRARY_GROUP_HANDLES_NAME`](#ext_pipeline_library_group_handles_name)
- [`EXT_PIPELINE_LIBRARY_GROUP_HANDLES_SPEC_VERSION`](#ext_pipeline_library_group_handles_spec_version)
- [`EXT_PIPELINE_PROPERTIES_NAME`](#ext_pipeline_properties_name)
- [`EXT_PIPELINE_PROPERTIES_SPEC_VERSION`](#ext_pipeline_properties_spec_version)
- [`EXT_PIPELINE_PROTECTED_ACCESS_NAME`](#ext_pipeline_protected_access_name)
- [`EXT_PIPELINE_PROTECTED_ACCESS_SPEC_VERSION`](#ext_pipeline_protected_access_spec_version)
- [`EXT_PIPELINE_ROBUSTNESS_NAME`](#ext_pipeline_robustness_name)
- [`EXT_PIPELINE_ROBUSTNESS_SPEC_VERSION`](#ext_pipeline_robustness_spec_version)
- [`EXT_POST_DEPTH_COVERAGE_NAME`](#ext_post_depth_coverage_name)
- [`EXT_POST_DEPTH_COVERAGE_SPEC_VERSION`](#ext_post_depth_coverage_spec_version)
- [`EXT_PRIMITIVES_GENERATED_QUERY_NAME`](#ext_primitives_generated_query_name)
- [`EXT_PRIMITIVES_GENERATED_QUERY_SPEC_VERSION`](#ext_primitives_generated_query_spec_version)
- [`EXT_PRIMITIVE_TOPOLOGY_LIST_RESTART_NAME`](#ext_primitive_topology_list_restart_name)
- [`EXT_PRIMITIVE_TOPOLOGY_LIST_RESTART_SPEC_VERSION`](#ext_primitive_topology_list_restart_spec_version)
- [`EXT_PRIVATE_DATA_NAME`](#ext_private_data_name)
- [`EXT_PRIVATE_DATA_SPEC_VERSION`](#ext_private_data_spec_version)
- [`EXT_PROVOKING_VERTEX_NAME`](#ext_provoking_vertex_name)
- [`EXT_PROVOKING_VERTEX_SPEC_VERSION`](#ext_provoking_vertex_spec_version)
- [`EXT_QUEUE_FAMILY_FOREIGN_NAME`](#ext_queue_family_foreign_name)
- [`EXT_QUEUE_FAMILY_FOREIGN_SPEC_VERSION`](#ext_queue_family_foreign_spec_version)
- [`EXT_RASTERIZATION_ORDER_ATTACHMENT_ACCESS_NAME`](#ext_rasterization_order_attachment_access_name)
- [`EXT_RASTERIZATION_ORDER_ATTACHMENT_ACCESS_SPEC_VERSION`](#ext_rasterization_order_attachment_access_spec_version)
- [`EXT_RGBA10X6_FORMATS_NAME`](#ext_rgba10x6_formats_name)
- [`EXT_RGBA10X6_FORMATS_SPEC_VERSION`](#ext_rgba10x6_formats_spec_version)
- [`EXT_ROBUSTNESS2_NAME`](#ext_robustness2_name)
- [`EXT_ROBUSTNESS2_SPEC_VERSION`](#ext_robustness2_spec_version)
- [`EXT_SAMPLER_FILTER_MINMAX_NAME`](#ext_sampler_filter_minmax_name)
- [`EXT_SAMPLER_FILTER_MINMAX_SPEC_VERSION`](#ext_sampler_filter_minmax_spec_version)
- [`EXT_SAMPLE_LOCATIONS_NAME`](#ext_sample_locations_name)
- [`EXT_SAMPLE_LOCATIONS_SPEC_VERSION`](#ext_sample_locations_spec_version)
- [`EXT_SCALAR_BLOCK_LAYOUT_NAME`](#ext_scalar_block_layout_name)
- [`EXT_SCALAR_BLOCK_LAYOUT_SPEC_VERSION`](#ext_scalar_block_layout_spec_version)
- [`EXT_SEPARATE_STENCIL_USAGE_NAME`](#ext_separate_stencil_usage_name)
- [`EXT_SEPARATE_STENCIL_USAGE_SPEC_VERSION`](#ext_separate_stencil_usage_spec_version)
- [`EXT_SHADER_ATOMIC_FLOAT2_NAME`](#ext_shader_atomic_float2_name)
- [`EXT_SHADER_ATOMIC_FLOAT2_SPEC_VERSION`](#ext_shader_atomic_float2_spec_version)
- [`EXT_SHADER_ATOMIC_FLOAT_NAME`](#ext_shader_atomic_float_name)
- [`EXT_SHADER_ATOMIC_FLOAT_SPEC_VERSION`](#ext_shader_atomic_float_spec_version)
- [`EXT_SHADER_DEMOTE_TO_HELPER_INVOCATION_NAME`](#ext_shader_demote_to_helper_invocation_name)
- [`EXT_SHADER_DEMOTE_TO_HELPER_INVOCATION_SPEC_VERSION`](#ext_shader_demote_to_helper_invocation_spec_version)
- [`EXT_SHADER_IMAGE_ATOMIC_INT64_NAME`](#ext_shader_image_atomic_int64_name)
- [`EXT_SHADER_IMAGE_ATOMIC_INT64_SPEC_VERSION`](#ext_shader_image_atomic_int64_spec_version)
- [`EXT_SHADER_MODULE_IDENTIFIER_NAME`](#ext_shader_module_identifier_name)
- [`EXT_SHADER_MODULE_IDENTIFIER_SPEC_VERSION`](#ext_shader_module_identifier_spec_version)
- [`EXT_SHADER_OBJECT_NAME`](#ext_shader_object_name)
- [`EXT_SHADER_OBJECT_SPEC_VERSION`](#ext_shader_object_spec_version)
- [`EXT_SHADER_STENCIL_EXPORT_NAME`](#ext_shader_stencil_export_name)
- [`EXT_SHADER_STENCIL_EXPORT_SPEC_VERSION`](#ext_shader_stencil_export_spec_version)
- [`EXT_SHADER_SUBGROUP_BALLOT_NAME`](#ext_shader_subgroup_ballot_name)
- [`EXT_SHADER_SUBGROUP_BALLOT_SPEC_VERSION`](#ext_shader_subgroup_ballot_spec_version)
- [`EXT_SHADER_SUBGROUP_VOTE_NAME`](#ext_shader_subgroup_vote_name)
- [`EXT_SHADER_SUBGROUP_VOTE_SPEC_VERSION`](#ext_shader_subgroup_vote_spec_version)
- [`EXT_SHADER_TILE_IMAGE_NAME`](#ext_shader_tile_image_name)
- [`EXT_SHADER_TILE_IMAGE_SPEC_VERSION`](#ext_shader_tile_image_spec_version)
- [`EXT_SHADER_VIEWPORT_INDEX_LAYER_NAME`](#ext_shader_viewport_index_layer_name)
- [`EXT_SHADER_VIEWPORT_INDEX_LAYER_SPEC_VERSION`](#ext_shader_viewport_index_layer_spec_version)
- [`EXT_SUBGROUP_SIZE_CONTROL_NAME`](#ext_subgroup_size_control_name)
- [`EXT_SUBGROUP_SIZE_CONTROL_SPEC_VERSION`](#ext_subgroup_size_control_spec_version)
- [`EXT_SUBPASS_MERGE_FEEDBACK_NAME`](#ext_subpass_merge_feedback_name)
- [`EXT_SUBPASS_MERGE_FEEDBACK_SPEC_VERSION`](#ext_subpass_merge_feedback_spec_version)
- [`EXT_SURFACE_MAINTENANCE1_NAME`](#ext_surface_maintenance1_name)
- [`EXT_SURFACE_MAINTENANCE1_SPEC_VERSION`](#ext_surface_maintenance1_spec_version)
- [`EXT_SWAPCHAIN_COLORSPACE_NAME`](#ext_swapchain_colorspace_name)
- [`EXT_SWAPCHAIN_COLORSPACE_SPEC_VERSION`](#ext_swapchain_colorspace_spec_version)
- [`EXT_SWAPCHAIN_MAINTENANCE1_NAME`](#ext_swapchain_maintenance1_name)
- [`EXT_SWAPCHAIN_MAINTENANCE1_SPEC_VERSION`](#ext_swapchain_maintenance1_spec_version)
- [`EXT_TEXEL_BUFFER_ALIGNMENT_NAME`](#ext_texel_buffer_alignment_name)
- [`EXT_TEXEL_BUFFER_ALIGNMENT_SPEC_VERSION`](#ext_texel_buffer_alignment_spec_version)
- [`EXT_TEXTURE_COMPRESSION_ASTC_HDR_NAME`](#ext_texture_compression_astc_hdr_name)
- [`EXT_TEXTURE_COMPRESSION_ASTC_HDR_SPEC_VERSION`](#ext_texture_compression_astc_hdr_spec_version)
- [`EXT_TOOLING_INFO_NAME`](#ext_tooling_info_name)
- [`EXT_TOOLING_INFO_SPEC_VERSION`](#ext_tooling_info_spec_version)
- [`EXT_TRANSFORM_FEEDBACK_NAME`](#ext_transform_feedback_name)
- [`EXT_TRANSFORM_FEEDBACK_SPEC_VERSION`](#ext_transform_feedback_spec_version)
- [`EXT_VALIDATION_CACHE_NAME`](#ext_validation_cache_name)
- [`EXT_VALIDATION_CACHE_SPEC_VERSION`](#ext_validation_cache_spec_version)
- [`EXT_VALIDATION_FEATURES_NAME`](#ext_validation_features_name)
- [`EXT_VALIDATION_FEATURES_SPEC_VERSION`](#ext_validation_features_spec_version)
- [`EXT_VALIDATION_FLAGS_NAME`](#ext_validation_flags_name)
- [`EXT_VALIDATION_FLAGS_SPEC_VERSION`](#ext_validation_flags_spec_version)
- [`EXT_VERTEX_ATTRIBUTE_DIVISOR_NAME`](#ext_vertex_attribute_divisor_name)
- [`EXT_VERTEX_ATTRIBUTE_DIVISOR_SPEC_VERSION`](#ext_vertex_attribute_divisor_spec_version)
- [`EXT_VERTEX_INPUT_DYNAMIC_STATE_NAME`](#ext_vertex_input_dynamic_state_name)
- [`EXT_VERTEX_INPUT_DYNAMIC_STATE_SPEC_VERSION`](#ext_vertex_input_dynamic_state_spec_version)
- [`EXT_YCBCR_2PLANE_444_FORMATS_NAME`](#ext_ycbcr_2plane_444_formats_name)
- [`EXT_YCBCR_2PLANE_444_FORMATS_SPEC_VERSION`](#ext_ycbcr_2plane_444_formats_spec_version)
- [`EXT_YCBCR_IMAGE_ARRAYS_NAME`](#ext_ycbcr_image_arrays_name)
- [`EXT_YCBCR_IMAGE_ARRAYS_SPEC_VERSION`](#ext_ycbcr_image_arrays_spec_version)
- [`FUCHSIA_BUFFER_COLLECTION_NAME`](#fuchsia_buffer_collection_name)
- [`FUCHSIA_BUFFER_COLLECTION_SPEC_VERSION`](#fuchsia_buffer_collection_spec_version)
- [`FUCHSIA_EXTERNAL_MEMORY_NAME`](#fuchsia_external_memory_name)
- [`FUCHSIA_EXTERNAL_MEMORY_SPEC_VERSION`](#fuchsia_external_memory_spec_version)
- [`FUCHSIA_EXTERNAL_SEMAPHORE_NAME`](#fuchsia_external_semaphore_name)
- [`FUCHSIA_EXTERNAL_SEMAPHORE_SPEC_VERSION`](#fuchsia_external_semaphore_spec_version)
- [`FUCHSIA_IMAGEPIPE_SURFACE_NAME`](#fuchsia_imagepipe_surface_name)
- [`FUCHSIA_IMAGEPIPE_SURFACE_SPEC_VERSION`](#fuchsia_imagepipe_surface_spec_version)
- [`GGP_FRAME_TOKEN_NAME`](#ggp_frame_token_name)
- [`GGP_FRAME_TOKEN_SPEC_VERSION`](#ggp_frame_token_spec_version)
- [`GGP_STREAM_DESCRIPTOR_SURFACE_NAME`](#ggp_stream_descriptor_surface_name)
- [`GGP_STREAM_DESCRIPTOR_SURFACE_SPEC_VERSION`](#ggp_stream_descriptor_surface_spec_version)
- [`GOOGLE_DECORATE_STRING_NAME`](#google_decorate_string_name)
- [`GOOGLE_DECORATE_STRING_SPEC_VERSION`](#google_decorate_string_spec_version)
- [`GOOGLE_DISPLAY_TIMING_NAME`](#google_display_timing_name)
- [`GOOGLE_DISPLAY_TIMING_SPEC_VERSION`](#google_display_timing_spec_version)
- [`GOOGLE_HLSL_FUNCTIONALITY1_NAME`](#google_hlsl_functionality1_name)
- [`GOOGLE_HLSL_FUNCTIONALITY1_SPEC_VERSION`](#google_hlsl_functionality1_spec_version)
- [`GOOGLE_SURFACELESS_QUERY_NAME`](#google_surfaceless_query_name)
- [`GOOGLE_SURFACELESS_QUERY_SPEC_VERSION`](#google_surfaceless_query_spec_version)
- [`GOOGLE_USER_TYPE_NAME`](#google_user_type_name)
- [`GOOGLE_USER_TYPE_SPEC_VERSION`](#google_user_type_spec_version)
- [`HUAWEI_CLUSTER_CULLING_SHADER_NAME`](#huawei_cluster_culling_shader_name)
- [`HUAWEI_CLUSTER_CULLING_SHADER_SPEC_VERSION`](#huawei_cluster_culling_shader_spec_version)
- [`HUAWEI_INVOCATION_MASK_NAME`](#huawei_invocation_mask_name)
- [`HUAWEI_INVOCATION_MASK_SPEC_VERSION`](#huawei_invocation_mask_spec_version)
- [`HUAWEI_SUBPASS_SHADING_NAME`](#huawei_subpass_shading_name)
- [`HUAWEI_SUBPASS_SHADING_SPEC_VERSION`](#huawei_subpass_shading_spec_version)
- [`IMG_FILTER_CUBIC_NAME`](#img_filter_cubic_name)
- [`IMG_FILTER_CUBIC_SPEC_VERSION`](#img_filter_cubic_spec_version)
- [`IMG_FORMAT_PVRTC_NAME`](#img_format_pvrtc_name)
- [`IMG_FORMAT_PVRTC_SPEC_VERSION`](#img_format_pvrtc_spec_version)
- [`IMG_RELAXED_LINE_RASTERIZATION_NAME`](#img_relaxed_line_rasterization_name)
- [`IMG_RELAXED_LINE_RASTERIZATION_SPEC_VERSION`](#img_relaxed_line_rasterization_spec_version)
- [`INTEL_PERFORMANCE_QUERY_NAME`](#intel_performance_query_name)
- [`INTEL_PERFORMANCE_QUERY_SPEC_VERSION`](#intel_performance_query_spec_version)
- [`INTEL_SHADER_INTEGER_FUNCTIONS2_NAME`](#intel_shader_integer_functions2_name)
- [`INTEL_SHADER_INTEGER_FUNCTIONS2_SPEC_VERSION`](#intel_shader_integer_functions2_spec_version)
- [`KHR_16BIT_STORAGE_NAME`](#khr_16bit_storage_name)
- [`KHR_16BIT_STORAGE_SPEC_VERSION`](#khr_16bit_storage_spec_version)
- [`KHR_8BIT_STORAGE_NAME`](#khr_8bit_storage_name)
- [`KHR_8BIT_STORAGE_SPEC_VERSION`](#khr_8bit_storage_spec_version)
- [`KHR_ACCELERATION_STRUCTURE_NAME`](#khr_acceleration_structure_name)
- [`KHR_ACCELERATION_STRUCTURE_SPEC_VERSION`](#khr_acceleration_structure_spec_version)
- [`KHR_ANDROID_SURFACE_NAME`](#khr_android_surface_name)
- [`KHR_ANDROID_SURFACE_SPEC_VERSION`](#khr_android_surface_spec_version)
- [`KHR_BIND_MEMORY2_NAME`](#khr_bind_memory2_name)
- [`KHR_BIND_MEMORY2_SPEC_VERSION`](#khr_bind_memory2_spec_version)
- [`KHR_BUFFER_DEVICE_ADDRESS_NAME`](#khr_buffer_device_address_name)
- [`KHR_BUFFER_DEVICE_ADDRESS_SPEC_VERSION`](#khr_buffer_device_address_spec_version)
- [`KHR_CALIBRATED_TIMESTAMPS_NAME`](#khr_calibrated_timestamps_name)
- [`KHR_CALIBRATED_TIMESTAMPS_SPEC_VERSION`](#khr_calibrated_timestamps_spec_version)
- [`KHR_COOPERATIVE_MATRIX_NAME`](#khr_cooperative_matrix_name)
- [`KHR_COOPERATIVE_MATRIX_SPEC_VERSION`](#khr_cooperative_matrix_spec_version)
- [`KHR_COPY_COMMANDS2_NAME`](#khr_copy_commands2_name)
- [`KHR_COPY_COMMANDS2_SPEC_VERSION`](#khr_copy_commands2_spec_version)
- [`KHR_CREATE_RENDERPASS2_NAME`](#khr_create_renderpass2_name)
- [`KHR_CREATE_RENDERPASS2_SPEC_VERSION`](#khr_create_renderpass2_spec_version)
- [`KHR_DEDICATED_ALLOCATION_NAME`](#khr_dedicated_allocation_name)
- [`KHR_DEDICATED_ALLOCATION_SPEC_VERSION`](#khr_dedicated_allocation_spec_version)
- [`KHR_DEFERRED_HOST_OPERATIONS_NAME`](#khr_deferred_host_operations_name)
- [`KHR_DEFERRED_HOST_OPERATIONS_SPEC_VERSION`](#khr_deferred_host_operations_spec_version)
- [`KHR_DEPTH_STENCIL_RESOLVE_NAME`](#khr_depth_stencil_resolve_name)
- [`KHR_DEPTH_STENCIL_RESOLVE_SPEC_VERSION`](#khr_depth_stencil_resolve_spec_version)
- [`KHR_DESCRIPTOR_UPDATE_TEMPLATE_NAME`](#khr_descriptor_update_template_name)
- [`KHR_DESCRIPTOR_UPDATE_TEMPLATE_SPEC_VERSION`](#khr_descriptor_update_template_spec_version)
- [`KHR_DEVICE_GROUP_CREATION_NAME`](#khr_device_group_creation_name)
- [`KHR_DEVICE_GROUP_CREATION_SPEC_VERSION`](#khr_device_group_creation_spec_version)
- [`KHR_DEVICE_GROUP_NAME`](#khr_device_group_name)
- [`KHR_DEVICE_GROUP_SPEC_VERSION`](#khr_device_group_spec_version)
- [`KHR_DISPLAY_NAME`](#khr_display_name)
- [`KHR_DISPLAY_SPEC_VERSION`](#khr_display_spec_version)
- [`KHR_DISPLAY_SWAPCHAIN_NAME`](#khr_display_swapchain_name)
- [`KHR_DISPLAY_SWAPCHAIN_SPEC_VERSION`](#khr_display_swapchain_spec_version)
- [`KHR_DRAW_INDIRECT_COUNT_NAME`](#khr_draw_indirect_count_name)
- [`KHR_DRAW_INDIRECT_COUNT_SPEC_VERSION`](#khr_draw_indirect_count_spec_version)
- [`KHR_DRIVER_PROPERTIES_NAME`](#khr_driver_properties_name)
- [`KHR_DRIVER_PROPERTIES_SPEC_VERSION`](#khr_driver_properties_spec_version)
- [`KHR_DYNAMIC_RENDERING_LOCAL_READ_NAME`](#khr_dynamic_rendering_local_read_name)
- [`KHR_DYNAMIC_RENDERING_LOCAL_READ_SPEC_VERSION`](#khr_dynamic_rendering_local_read_spec_version)
- [`KHR_DYNAMIC_RENDERING_NAME`](#khr_dynamic_rendering_name)
- [`KHR_DYNAMIC_RENDERING_SPEC_VERSION`](#khr_dynamic_rendering_spec_version)
- [`KHR_EXTERNAL_FENCE_CAPABILITIES_NAME`](#khr_external_fence_capabilities_name)
- [`KHR_EXTERNAL_FENCE_CAPABILITIES_SPEC_VERSION`](#khr_external_fence_capabilities_spec_version)
- [`KHR_EXTERNAL_FENCE_FD_NAME`](#khr_external_fence_fd_name)
- [`KHR_EXTERNAL_FENCE_FD_SPEC_VERSION`](#khr_external_fence_fd_spec_version)
- [`KHR_EXTERNAL_FENCE_NAME`](#khr_external_fence_name)
- [`KHR_EXTERNAL_FENCE_SPEC_VERSION`](#khr_external_fence_spec_version)
- [`KHR_EXTERNAL_FENCE_WIN32_NAME`](#khr_external_fence_win32_name)
- [`KHR_EXTERNAL_FENCE_WIN32_SPEC_VERSION`](#khr_external_fence_win32_spec_version)
- [`KHR_EXTERNAL_MEMORY_CAPABILITIES_NAME`](#khr_external_memory_capabilities_name)
- [`KHR_EXTERNAL_MEMORY_CAPABILITIES_SPEC_VERSION`](#khr_external_memory_capabilities_spec_version)
- [`KHR_EXTERNAL_MEMORY_FD_NAME`](#khr_external_memory_fd_name)
- [`KHR_EXTERNAL_MEMORY_FD_SPEC_VERSION`](#khr_external_memory_fd_spec_version)
- [`KHR_EXTERNAL_MEMORY_NAME`](#khr_external_memory_name)
- [`KHR_EXTERNAL_MEMORY_SPEC_VERSION`](#khr_external_memory_spec_version)
- [`KHR_EXTERNAL_MEMORY_WIN32_NAME`](#khr_external_memory_win32_name)
- [`KHR_EXTERNAL_MEMORY_WIN32_SPEC_VERSION`](#khr_external_memory_win32_spec_version)
- [`KHR_EXTERNAL_SEMAPHORE_CAPABILITIES_NAME`](#khr_external_semaphore_capabilities_name)
- [`KHR_EXTERNAL_SEMAPHORE_CAPABILITIES_SPEC_VERSION`](#khr_external_semaphore_capabilities_spec_version)
- [`KHR_EXTERNAL_SEMAPHORE_FD_NAME`](#khr_external_semaphore_fd_name)
- [`KHR_EXTERNAL_SEMAPHORE_FD_SPEC_VERSION`](#khr_external_semaphore_fd_spec_version)
- [`KHR_EXTERNAL_SEMAPHORE_NAME`](#khr_external_semaphore_name)
- [`KHR_EXTERNAL_SEMAPHORE_SPEC_VERSION`](#khr_external_semaphore_spec_version)
- [`KHR_EXTERNAL_SEMAPHORE_WIN32_NAME`](#khr_external_semaphore_win32_name)
- [`KHR_EXTERNAL_SEMAPHORE_WIN32_SPEC_VERSION`](#khr_external_semaphore_win32_spec_version)
- [`KHR_FORMAT_FEATURE_FLAGS2_NAME`](#khr_format_feature_flags2_name)
- [`KHR_FORMAT_FEATURE_FLAGS2_SPEC_VERSION`](#khr_format_feature_flags2_spec_version)
- [`KHR_FRAGMENT_SHADER_BARYCENTRIC_NAME`](#khr_fragment_shader_barycentric_name)
- [`KHR_FRAGMENT_SHADER_BARYCENTRIC_SPEC_VERSION`](#khr_fragment_shader_barycentric_spec_version)
- [`KHR_FRAGMENT_SHADING_RATE_NAME`](#khr_fragment_shading_rate_name)
- [`KHR_FRAGMENT_SHADING_RATE_SPEC_VERSION`](#khr_fragment_shading_rate_spec_version)
- [`KHR_GET_DISPLAY_PROPERTIES2_NAME`](#khr_get_display_properties2_name)
- [`KHR_GET_DISPLAY_PROPERTIES2_SPEC_VERSION`](#khr_get_display_properties2_spec_version)
- [`KHR_GET_MEMORY_REQUIREMENTS2_NAME`](#khr_get_memory_requirements2_name)
- [`KHR_GET_MEMORY_REQUIREMENTS2_SPEC_VERSION`](#khr_get_memory_requirements2_spec_version)
- [`KHR_GET_PHYSICAL_DEVICE_PROPERTIES2_NAME`](#khr_get_physical_device_properties2_name)
- [`KHR_GET_PHYSICAL_DEVICE_PROPERTIES2_SPEC_VERSION`](#khr_get_physical_device_properties2_spec_version)
- [`KHR_GET_SURFACE_CAPABILITIES2_NAME`](#khr_get_surface_capabilities2_name)
- [`KHR_GET_SURFACE_CAPABILITIES2_SPEC_VERSION`](#khr_get_surface_capabilities2_spec_version)
- [`KHR_GLOBAL_PRIORITY_NAME`](#khr_global_priority_name)
- [`KHR_GLOBAL_PRIORITY_SPEC_VERSION`](#khr_global_priority_spec_version)
- [`KHR_IMAGELESS_FRAMEBUFFER_NAME`](#khr_imageless_framebuffer_name)
- [`KHR_IMAGELESS_FRAMEBUFFER_SPEC_VERSION`](#khr_imageless_framebuffer_spec_version)
- [`KHR_IMAGE_FORMAT_LIST_NAME`](#khr_image_format_list_name)
- [`KHR_IMAGE_FORMAT_LIST_SPEC_VERSION`](#khr_image_format_list_spec_version)
- [`KHR_INCREMENTAL_PRESENT_NAME`](#khr_incremental_present_name)
- [`KHR_INCREMENTAL_PRESENT_SPEC_VERSION`](#khr_incremental_present_spec_version)
- [`KHR_INDEX_TYPE_UINT8_NAME`](#khr_index_type_uint8_name)
- [`KHR_INDEX_TYPE_UINT8_SPEC_VERSION`](#khr_index_type_uint8_spec_version)
- [`KHR_LINE_RASTERIZATION_NAME`](#khr_line_rasterization_name)
- [`KHR_LINE_RASTERIZATION_SPEC_VERSION`](#khr_line_rasterization_spec_version)
- [`KHR_LOAD_STORE_OP_NONE_NAME`](#khr_load_store_op_none_name)
- [`KHR_LOAD_STORE_OP_NONE_SPEC_VERSION`](#khr_load_store_op_none_spec_version)
- [`KHR_MAINTENANCE1_NAME`](#khr_maintenance1_name)
- [`KHR_MAINTENANCE1_SPEC_VERSION`](#khr_maintenance1_spec_version)
- [`KHR_MAINTENANCE2_NAME`](#khr_maintenance2_name)
- [`KHR_MAINTENANCE2_SPEC_VERSION`](#khr_maintenance2_spec_version)
- [`KHR_MAINTENANCE3_NAME`](#khr_maintenance3_name)
- [`KHR_MAINTENANCE3_SPEC_VERSION`](#khr_maintenance3_spec_version)
- [`KHR_MAINTENANCE4_NAME`](#khr_maintenance4_name)
- [`KHR_MAINTENANCE4_SPEC_VERSION`](#khr_maintenance4_spec_version)
- [`KHR_MAINTENANCE5_NAME`](#khr_maintenance5_name)
- [`KHR_MAINTENANCE5_SPEC_VERSION`](#khr_maintenance5_spec_version)
- [`KHR_MAINTENANCE6_NAME`](#khr_maintenance6_name)
- [`KHR_MAINTENANCE6_SPEC_VERSION`](#khr_maintenance6_spec_version)
- [`KHR_MAP_MEMORY2_NAME`](#khr_map_memory2_name)
- [`KHR_MAP_MEMORY2_SPEC_VERSION`](#khr_map_memory2_spec_version)
- [`KHR_MULTIVIEW_NAME`](#khr_multiview_name)
- [`KHR_MULTIVIEW_SPEC_VERSION`](#khr_multiview_spec_version)
- [`KHR_PERFORMANCE_QUERY_NAME`](#khr_performance_query_name)
- [`KHR_PERFORMANCE_QUERY_SPEC_VERSION`](#khr_performance_query_spec_version)
- [`KHR_PIPELINE_EXECUTABLE_PROPERTIES_NAME`](#khr_pipeline_executable_properties_name)
- [`KHR_PIPELINE_EXECUTABLE_PROPERTIES_SPEC_VERSION`](#khr_pipeline_executable_properties_spec_version)
- [`KHR_PIPELINE_LIBRARY_NAME`](#khr_pipeline_library_name)
- [`KHR_PIPELINE_LIBRARY_SPEC_VERSION`](#khr_pipeline_library_spec_version)
- [`KHR_PORTABILITY_ENUMERATION_NAME`](#khr_portability_enumeration_name)
- [`KHR_PORTABILITY_ENUMERATION_SPEC_VERSION`](#khr_portability_enumeration_spec_version)
- [`KHR_PORTABILITY_SUBSET_NAME`](#khr_portability_subset_name)
- [`KHR_PORTABILITY_SUBSET_SPEC_VERSION`](#khr_portability_subset_spec_version)
- [`KHR_PRESENT_ID_NAME`](#khr_present_id_name)
- [`KHR_PRESENT_ID_SPEC_VERSION`](#khr_present_id_spec_version)
- [`KHR_PRESENT_WAIT_NAME`](#khr_present_wait_name)
- [`KHR_PRESENT_WAIT_SPEC_VERSION`](#khr_present_wait_spec_version)
- [`KHR_PUSH_DESCRIPTOR_NAME`](#khr_push_descriptor_name)
- [`KHR_PUSH_DESCRIPTOR_SPEC_VERSION`](#khr_push_descriptor_spec_version)
- [`KHR_RAY_QUERY_NAME`](#khr_ray_query_name)
- [`KHR_RAY_QUERY_SPEC_VERSION`](#khr_ray_query_spec_version)
- [`KHR_RAY_TRACING_MAINTENANCE1_NAME`](#khr_ray_tracing_maintenance1_name)
- [`KHR_RAY_TRACING_MAINTENANCE1_SPEC_VERSION`](#khr_ray_tracing_maintenance1_spec_version)
- [`KHR_RAY_TRACING_PIPELINE_NAME`](#khr_ray_tracing_pipeline_name)
- [`KHR_RAY_TRACING_PIPELINE_SPEC_VERSION`](#khr_ray_tracing_pipeline_spec_version)
- [`KHR_RAY_TRACING_POSITION_FETCH_NAME`](#khr_ray_tracing_position_fetch_name)
- [`KHR_RAY_TRACING_POSITION_FETCH_SPEC_VERSION`](#khr_ray_tracing_position_fetch_spec_version)
- [`KHR_RELAXED_BLOCK_LAYOUT_NAME`](#khr_relaxed_block_layout_name)
- [`KHR_RELAXED_BLOCK_LAYOUT_SPEC_VERSION`](#khr_relaxed_block_layout_spec_version)
- [`KHR_SAMPLER_MIRROR_CLAMP_TO_EDGE_NAME`](#khr_sampler_mirror_clamp_to_edge_name)
- [`KHR_SAMPLER_MIRROR_CLAMP_TO_EDGE_SPEC_VERSION`](#khr_sampler_mirror_clamp_to_edge_spec_version)
- [`KHR_SAMPLER_YCBCR_CONVERSION_NAME`](#khr_sampler_ycbcr_conversion_name)
- [`KHR_SAMPLER_YCBCR_CONVERSION_SPEC_VERSION`](#khr_sampler_ycbcr_conversion_spec_version)
- [`KHR_SEPARATE_DEPTH_STENCIL_LAYOUTS_NAME`](#khr_separate_depth_stencil_layouts_name)
- [`KHR_SEPARATE_DEPTH_STENCIL_LAYOUTS_SPEC_VERSION`](#khr_separate_depth_stencil_layouts_spec_version)
- [`KHR_SHADER_ATOMIC_INT64_NAME`](#khr_shader_atomic_int64_name)
- [`KHR_SHADER_ATOMIC_INT64_SPEC_VERSION`](#khr_shader_atomic_int64_spec_version)
- [`KHR_SHADER_CLOCK_NAME`](#khr_shader_clock_name)
- [`KHR_SHADER_CLOCK_SPEC_VERSION`](#khr_shader_clock_spec_version)
- [`KHR_SHADER_DRAW_PARAMETERS_NAME`](#khr_shader_draw_parameters_name)
- [`KHR_SHADER_DRAW_PARAMETERS_SPEC_VERSION`](#khr_shader_draw_parameters_spec_version)
- [`KHR_SHADER_EXPECT_ASSUME_NAME`](#khr_shader_expect_assume_name)
- [`KHR_SHADER_EXPECT_ASSUME_SPEC_VERSION`](#khr_shader_expect_assume_spec_version)
- [`KHR_SHADER_FLOAT16_INT8_NAME`](#khr_shader_float16_int8_name)
- [`KHR_SHADER_FLOAT16_INT8_SPEC_VERSION`](#khr_shader_float16_int8_spec_version)
- [`KHR_SHADER_FLOAT_CONTROLS2_NAME`](#khr_shader_float_controls2_name)
- [`KHR_SHADER_FLOAT_CONTROLS2_SPEC_VERSION`](#khr_shader_float_controls2_spec_version)
- [`KHR_SHADER_FLOAT_CONTROLS_NAME`](#khr_shader_float_controls_name)
- [`KHR_SHADER_FLOAT_CONTROLS_SPEC_VERSION`](#khr_shader_float_controls_spec_version)
- [`KHR_SHADER_INTEGER_DOT_PRODUCT_NAME`](#khr_shader_integer_dot_product_name)
- [`KHR_SHADER_INTEGER_DOT_PRODUCT_SPEC_VERSION`](#khr_shader_integer_dot_product_spec_version)
- [`KHR_SHADER_MAXIMAL_RECONVERGENCE_NAME`](#khr_shader_maximal_reconvergence_name)
- [`KHR_SHADER_MAXIMAL_RECONVERGENCE_SPEC_VERSION`](#khr_shader_maximal_reconvergence_spec_version)
- [`KHR_SHADER_NON_SEMANTIC_INFO_NAME`](#khr_shader_non_semantic_info_name)
- [`KHR_SHADER_NON_SEMANTIC_INFO_SPEC_VERSION`](#khr_shader_non_semantic_info_spec_version)
- [`KHR_SHADER_QUAD_CONTROL_NAME`](#khr_shader_quad_control_name)
- [`KHR_SHADER_QUAD_CONTROL_SPEC_VERSION`](#khr_shader_quad_control_spec_version)
- [`KHR_SHADER_SUBGROUP_EXTENDED_TYPES_NAME`](#khr_shader_subgroup_extended_types_name)
- [`KHR_SHADER_SUBGROUP_EXTENDED_TYPES_SPEC_VERSION`](#khr_shader_subgroup_extended_types_spec_version)
- [`KHR_SHADER_SUBGROUP_ROTATE_NAME`](#khr_shader_subgroup_rotate_name)
- [`KHR_SHADER_SUBGROUP_ROTATE_SPEC_VERSION`](#khr_shader_subgroup_rotate_spec_version)
- [`KHR_SHADER_SUBGROUP_UNIFORM_CONTROL_FLOW_NAME`](#khr_shader_subgroup_uniform_control_flow_name)
- [`KHR_SHADER_SUBGROUP_UNIFORM_CONTROL_FLOW_SPEC_VERSION`](#khr_shader_subgroup_uniform_control_flow_spec_version)
- [`KHR_SHADER_TERMINATE_INVOCATION_NAME`](#khr_shader_terminate_invocation_name)
- [`KHR_SHADER_TERMINATE_INVOCATION_SPEC_VERSION`](#khr_shader_terminate_invocation_spec_version)
- [`KHR_SHARED_PRESENTABLE_IMAGE_NAME`](#khr_shared_presentable_image_name)
- [`KHR_SHARED_PRESENTABLE_IMAGE_SPEC_VERSION`](#khr_shared_presentable_image_spec_version)
- [`KHR_SPIRV_1_4_NAME`](#khr_spirv_1_4_name)
- [`KHR_SPIRV_1_4_SPEC_VERSION`](#khr_spirv_1_4_spec_version)
- [`KHR_STORAGE_BUFFER_STORAGE_CLASS_NAME`](#khr_storage_buffer_storage_class_name)
- [`KHR_STORAGE_BUFFER_STORAGE_CLASS_SPEC_VERSION`](#khr_storage_buffer_storage_class_spec_version)
- [`KHR_SURFACE_NAME`](#khr_surface_name)
- [`KHR_SURFACE_PROTECTED_CAPABILITIES_NAME`](#khr_surface_protected_capabilities_name)
- [`KHR_SURFACE_PROTECTED_CAPABILITIES_SPEC_VERSION`](#khr_surface_protected_capabilities_spec_version)
- [`KHR_SURFACE_SPEC_VERSION`](#khr_surface_spec_version)
- [`KHR_SWAPCHAIN_MUTABLE_FORMAT_NAME`](#khr_swapchain_mutable_format_name)
- [`KHR_SWAPCHAIN_MUTABLE_FORMAT_SPEC_VERSION`](#khr_swapchain_mutable_format_spec_version)
- [`KHR_SWAPCHAIN_NAME`](#khr_swapchain_name)
- [`KHR_SWAPCHAIN_SPEC_VERSION`](#khr_swapchain_spec_version)
- [`KHR_SYNCHRONIZATION2_NAME`](#khr_synchronization2_name)
- [`KHR_SYNCHRONIZATION2_SPEC_VERSION`](#khr_synchronization2_spec_version)
- [`KHR_TIMELINE_SEMAPHORE_NAME`](#khr_timeline_semaphore_name)
- [`KHR_TIMELINE_SEMAPHORE_SPEC_VERSION`](#khr_timeline_semaphore_spec_version)
- [`KHR_UNIFORM_BUFFER_STANDARD_LAYOUT_NAME`](#khr_uniform_buffer_standard_layout_name)
- [`KHR_UNIFORM_BUFFER_STANDARD_LAYOUT_SPEC_VERSION`](#khr_uniform_buffer_standard_layout_spec_version)
- [`KHR_VARIABLE_POINTERS_NAME`](#khr_variable_pointers_name)
- [`KHR_VARIABLE_POINTERS_SPEC_VERSION`](#khr_variable_pointers_spec_version)
- [`KHR_VERTEX_ATTRIBUTE_DIVISOR_NAME`](#khr_vertex_attribute_divisor_name)
- [`KHR_VERTEX_ATTRIBUTE_DIVISOR_SPEC_VERSION`](#khr_vertex_attribute_divisor_spec_version)
- [`KHR_VIDEO_DECODE_AV1_NAME`](#khr_video_decode_av1_name)
- [`KHR_VIDEO_DECODE_AV1_SPEC_VERSION`](#khr_video_decode_av1_spec_version)
- [`KHR_VIDEO_DECODE_H264_NAME`](#khr_video_decode_h264_name)
- [`KHR_VIDEO_DECODE_H264_SPEC_VERSION`](#khr_video_decode_h264_spec_version)
- [`KHR_VIDEO_DECODE_H265_NAME`](#khr_video_decode_h265_name)
- [`KHR_VIDEO_DECODE_H265_SPEC_VERSION`](#khr_video_decode_h265_spec_version)
- [`KHR_VIDEO_DECODE_QUEUE_NAME`](#khr_video_decode_queue_name)
- [`KHR_VIDEO_DECODE_QUEUE_SPEC_VERSION`](#khr_video_decode_queue_spec_version)
- [`KHR_VIDEO_ENCODE_H264_NAME`](#khr_video_encode_h264_name)
- [`KHR_VIDEO_ENCODE_H264_SPEC_VERSION`](#khr_video_encode_h264_spec_version)
- [`KHR_VIDEO_ENCODE_H265_NAME`](#khr_video_encode_h265_name)
- [`KHR_VIDEO_ENCODE_H265_SPEC_VERSION`](#khr_video_encode_h265_spec_version)
- [`KHR_VIDEO_ENCODE_QUEUE_NAME`](#khr_video_encode_queue_name)
- [`KHR_VIDEO_ENCODE_QUEUE_SPEC_VERSION`](#khr_video_encode_queue_spec_version)
- [`KHR_VIDEO_MAINTENANCE1_NAME`](#khr_video_maintenance1_name)
- [`KHR_VIDEO_MAINTENANCE1_SPEC_VERSION`](#khr_video_maintenance1_spec_version)
- [`KHR_VIDEO_QUEUE_NAME`](#khr_video_queue_name)
- [`KHR_VIDEO_QUEUE_SPEC_VERSION`](#khr_video_queue_spec_version)
- [`KHR_VULKAN_MEMORY_MODEL_NAME`](#khr_vulkan_memory_model_name)
- [`KHR_VULKAN_MEMORY_MODEL_SPEC_VERSION`](#khr_vulkan_memory_model_spec_version)
- [`KHR_WAYLAND_SURFACE_NAME`](#khr_wayland_surface_name)
- [`KHR_WAYLAND_SURFACE_SPEC_VERSION`](#khr_wayland_surface_spec_version)
- [`KHR_WIN32_KEYED_MUTEX_NAME`](#khr_win32_keyed_mutex_name)
- [`KHR_WIN32_KEYED_MUTEX_SPEC_VERSION`](#khr_win32_keyed_mutex_spec_version)
- [`KHR_WIN32_SURFACE_NAME`](#khr_win32_surface_name)
- [`KHR_WIN32_SURFACE_SPEC_VERSION`](#khr_win32_surface_spec_version)
- [`KHR_WORKGROUP_MEMORY_EXPLICIT_LAYOUT_NAME`](#khr_workgroup_memory_explicit_layout_name)
- [`KHR_WORKGROUP_MEMORY_EXPLICIT_LAYOUT_SPEC_VERSION`](#khr_workgroup_memory_explicit_layout_spec_version)
- [`KHR_XCB_SURFACE_NAME`](#khr_xcb_surface_name)
- [`KHR_XCB_SURFACE_SPEC_VERSION`](#khr_xcb_surface_spec_version)
- [`KHR_XLIB_SURFACE_NAME`](#khr_xlib_surface_name)
- [`KHR_XLIB_SURFACE_SPEC_VERSION`](#khr_xlib_surface_spec_version)
- [`KHR_ZERO_INITIALIZE_WORKGROUP_MEMORY_NAME`](#khr_zero_initialize_workgroup_memory_name)
- [`KHR_ZERO_INITIALIZE_WORKGROUP_MEMORY_SPEC_VERSION`](#khr_zero_initialize_workgroup_memory_spec_version)
- [`LUNARG_DIRECT_DRIVER_LOADING_NAME`](#lunarg_direct_driver_loading_name)
- [`LUNARG_DIRECT_DRIVER_LOADING_SPEC_VERSION`](#lunarg_direct_driver_loading_spec_version)
- [`MSFT_LAYERED_DRIVER_NAME`](#msft_layered_driver_name)
- [`MSFT_LAYERED_DRIVER_SPEC_VERSION`](#msft_layered_driver_spec_version)
- [`MVK_IOS_SURFACE_NAME`](#mvk_ios_surface_name)
- [`MVK_IOS_SURFACE_SPEC_VERSION`](#mvk_ios_surface_spec_version)
- [`MVK_MACOS_SURFACE_NAME`](#mvk_macos_surface_name)
- [`MVK_MACOS_SURFACE_SPEC_VERSION`](#mvk_macos_surface_spec_version)
- [`NN_VI_SURFACE_NAME`](#nn_vi_surface_name)
- [`NN_VI_SURFACE_SPEC_VERSION`](#nn_vi_surface_spec_version)
- [`NVX_BINARY_IMPORT_NAME`](#nvx_binary_import_name)
- [`NVX_BINARY_IMPORT_SPEC_VERSION`](#nvx_binary_import_spec_version)
- [`NVX_IMAGE_VIEW_HANDLE_NAME`](#nvx_image_view_handle_name)
- [`NVX_IMAGE_VIEW_HANDLE_SPEC_VERSION`](#nvx_image_view_handle_spec_version)
- [`NVX_MULTIVIEW_PER_VIEW_ATTRIBUTES_NAME`](#nvx_multiview_per_view_attributes_name)
- [`NVX_MULTIVIEW_PER_VIEW_ATTRIBUTES_SPEC_VERSION`](#nvx_multiview_per_view_attributes_spec_version)
- [`NV_ACQUIRE_WINRT_DISPLAY_NAME`](#nv_acquire_winrt_display_name)
- [`NV_ACQUIRE_WINRT_DISPLAY_SPEC_VERSION`](#nv_acquire_winrt_display_spec_version)
- [`NV_CLIP_SPACE_W_SCALING_NAME`](#nv_clip_space_w_scaling_name)
- [`NV_CLIP_SPACE_W_SCALING_SPEC_VERSION`](#nv_clip_space_w_scaling_spec_version)
- [`NV_COMPUTE_SHADER_DERIVATIVES_NAME`](#nv_compute_shader_derivatives_name)
- [`NV_COMPUTE_SHADER_DERIVATIVES_SPEC_VERSION`](#nv_compute_shader_derivatives_spec_version)
- [`NV_COOPERATIVE_MATRIX_NAME`](#nv_cooperative_matrix_name)
- [`NV_COOPERATIVE_MATRIX_SPEC_VERSION`](#nv_cooperative_matrix_spec_version)
- [`NV_COPY_MEMORY_INDIRECT_NAME`](#nv_copy_memory_indirect_name)
- [`NV_COPY_MEMORY_INDIRECT_SPEC_VERSION`](#nv_copy_memory_indirect_spec_version)
- [`NV_CORNER_SAMPLED_IMAGE_NAME`](#nv_corner_sampled_image_name)
- [`NV_CORNER_SAMPLED_IMAGE_SPEC_VERSION`](#nv_corner_sampled_image_spec_version)
- [`NV_COVERAGE_REDUCTION_MODE_NAME`](#nv_coverage_reduction_mode_name)
- [`NV_COVERAGE_REDUCTION_MODE_SPEC_VERSION`](#nv_coverage_reduction_mode_spec_version)
- [`NV_CUDA_KERNEL_LAUNCH_NAME`](#nv_cuda_kernel_launch_name)
- [`NV_CUDA_KERNEL_LAUNCH_SPEC_VERSION`](#nv_cuda_kernel_launch_spec_version)
- [`NV_DEDICATED_ALLOCATION_IMAGE_ALIASING_NAME`](#nv_dedicated_allocation_image_aliasing_name)
- [`NV_DEDICATED_ALLOCATION_IMAGE_ALIASING_SPEC_VERSION`](#nv_dedicated_allocation_image_aliasing_spec_version)
- [`NV_DEDICATED_ALLOCATION_NAME`](#nv_dedicated_allocation_name)
- [`NV_DEDICATED_ALLOCATION_SPEC_VERSION`](#nv_dedicated_allocation_spec_version)
- [`NV_DESCRIPTOR_POOL_OVERALLOCATION_NAME`](#nv_descriptor_pool_overallocation_name)
- [`NV_DESCRIPTOR_POOL_OVERALLOCATION_SPEC_VERSION`](#nv_descriptor_pool_overallocation_spec_version)
- [`NV_DEVICE_DIAGNOSTICS_CONFIG_NAME`](#nv_device_diagnostics_config_name)
- [`NV_DEVICE_DIAGNOSTICS_CONFIG_SPEC_VERSION`](#nv_device_diagnostics_config_spec_version)
- [`NV_DEVICE_DIAGNOSTIC_CHECKPOINTS_NAME`](#nv_device_diagnostic_checkpoints_name)
- [`NV_DEVICE_DIAGNOSTIC_CHECKPOINTS_SPEC_VERSION`](#nv_device_diagnostic_checkpoints_spec_version)
- [`NV_DEVICE_GENERATED_COMMANDS_COMPUTE_NAME`](#nv_device_generated_commands_compute_name)
- [`NV_DEVICE_GENERATED_COMMANDS_COMPUTE_SPEC_VERSION`](#nv_device_generated_commands_compute_spec_version)
- [`NV_DEVICE_GENERATED_COMMANDS_NAME`](#nv_device_generated_commands_name)
- [`NV_DEVICE_GENERATED_COMMANDS_SPEC_VERSION`](#nv_device_generated_commands_spec_version)
- [`NV_DISPLACEMENT_MICROMAP_NAME`](#nv_displacement_micromap_name)
- [`NV_DISPLACEMENT_MICROMAP_SPEC_VERSION`](#nv_displacement_micromap_spec_version)
- [`NV_EXTENDED_SPARSE_ADDRESS_SPACE_NAME`](#nv_extended_sparse_address_space_name)
- [`NV_EXTENDED_SPARSE_ADDRESS_SPACE_SPEC_VERSION`](#nv_extended_sparse_address_space_spec_version)
- [`NV_EXTERNAL_MEMORY_CAPABILITIES_NAME`](#nv_external_memory_capabilities_name)
- [`NV_EXTERNAL_MEMORY_CAPABILITIES_SPEC_VERSION`](#nv_external_memory_capabilities_spec_version)
- [`NV_EXTERNAL_MEMORY_NAME`](#nv_external_memory_name)
- [`NV_EXTERNAL_MEMORY_RDMA_NAME`](#nv_external_memory_rdma_name)
- [`NV_EXTERNAL_MEMORY_RDMA_SPEC_VERSION`](#nv_external_memory_rdma_spec_version)
- [`NV_EXTERNAL_MEMORY_SPEC_VERSION`](#nv_external_memory_spec_version)
- [`NV_EXTERNAL_MEMORY_WIN32_NAME`](#nv_external_memory_win32_name)
- [`NV_EXTERNAL_MEMORY_WIN32_SPEC_VERSION`](#nv_external_memory_win32_spec_version)
- [`NV_FILL_RECTANGLE_NAME`](#nv_fill_rectangle_name)
- [`NV_FILL_RECTANGLE_SPEC_VERSION`](#nv_fill_rectangle_spec_version)
- [`NV_FRAGMENT_COVERAGE_TO_COLOR_NAME`](#nv_fragment_coverage_to_color_name)
- [`NV_FRAGMENT_COVERAGE_TO_COLOR_SPEC_VERSION`](#nv_fragment_coverage_to_color_spec_version)
- [`NV_FRAGMENT_SHADER_BARYCENTRIC_NAME`](#nv_fragment_shader_barycentric_name)
- [`NV_FRAGMENT_SHADER_BARYCENTRIC_SPEC_VERSION`](#nv_fragment_shader_barycentric_spec_version)
- [`NV_FRAGMENT_SHADING_RATE_ENUMS_NAME`](#nv_fragment_shading_rate_enums_name)
- [`NV_FRAGMENT_SHADING_RATE_ENUMS_SPEC_VERSION`](#nv_fragment_shading_rate_enums_spec_version)
- [`NV_FRAMEBUFFER_MIXED_SAMPLES_NAME`](#nv_framebuffer_mixed_samples_name)
- [`NV_FRAMEBUFFER_MIXED_SAMPLES_SPEC_VERSION`](#nv_framebuffer_mixed_samples_spec_version)
- [`NV_GEOMETRY_SHADER_PASSTHROUGH_NAME`](#nv_geometry_shader_passthrough_name)
- [`NV_GEOMETRY_SHADER_PASSTHROUGH_SPEC_VERSION`](#nv_geometry_shader_passthrough_spec_version)
- [`NV_GLSL_SHADER_NAME`](#nv_glsl_shader_name)
- [`NV_GLSL_SHADER_SPEC_VERSION`](#nv_glsl_shader_spec_version)
- [`NV_INHERITED_VIEWPORT_SCISSOR_NAME`](#nv_inherited_viewport_scissor_name)
- [`NV_INHERITED_VIEWPORT_SCISSOR_SPEC_VERSION`](#nv_inherited_viewport_scissor_spec_version)
- [`NV_LINEAR_COLOR_ATTACHMENT_NAME`](#nv_linear_color_attachment_name)
- [`NV_LINEAR_COLOR_ATTACHMENT_SPEC_VERSION`](#nv_linear_color_attachment_spec_version)
- [`NV_LOW_LATENCY2_NAME`](#nv_low_latency2_name)
- [`NV_LOW_LATENCY2_SPEC_VERSION`](#nv_low_latency2_spec_version)
- [`NV_LOW_LATENCY_NAME`](#nv_low_latency_name)
- [`NV_LOW_LATENCY_SPEC_VERSION`](#nv_low_latency_spec_version)
- [`NV_MEMORY_DECOMPRESSION_NAME`](#nv_memory_decompression_name)
- [`NV_MEMORY_DECOMPRESSION_SPEC_VERSION`](#nv_memory_decompression_spec_version)
- [`NV_MESH_SHADER_NAME`](#nv_mesh_shader_name)
- [`NV_MESH_SHADER_SPEC_VERSION`](#nv_mesh_shader_spec_version)
- [`NV_OPTICAL_FLOW_NAME`](#nv_optical_flow_name)
- [`NV_OPTICAL_FLOW_SPEC_VERSION`](#nv_optical_flow_spec_version)
- [`NV_PER_STAGE_DESCRIPTOR_SET_NAME`](#nv_per_stage_descriptor_set_name)
- [`NV_PER_STAGE_DESCRIPTOR_SET_SPEC_VERSION`](#nv_per_stage_descriptor_set_spec_version)
- [`NV_PRESENT_BARRIER_NAME`](#nv_present_barrier_name)
- [`NV_PRESENT_BARRIER_SPEC_VERSION`](#nv_present_barrier_spec_version)
- [`NV_RAW_ACCESS_CHAINS_NAME`](#nv_raw_access_chains_name)
- [`NV_RAW_ACCESS_CHAINS_SPEC_VERSION`](#nv_raw_access_chains_spec_version)
- [`NV_RAY_TRACING_INVOCATION_REORDER_NAME`](#nv_ray_tracing_invocation_reorder_name)
- [`NV_RAY_TRACING_INVOCATION_REORDER_SPEC_VERSION`](#nv_ray_tracing_invocation_reorder_spec_version)
- [`NV_RAY_TRACING_MOTION_BLUR_NAME`](#nv_ray_tracing_motion_blur_name)
- [`NV_RAY_TRACING_MOTION_BLUR_SPEC_VERSION`](#nv_ray_tracing_motion_blur_spec_version)
- [`NV_RAY_TRACING_NAME`](#nv_ray_tracing_name)
- [`NV_RAY_TRACING_SPEC_VERSION`](#nv_ray_tracing_spec_version)
- [`NV_RAY_TRACING_VALIDATION_NAME`](#nv_ray_tracing_validation_name)
- [`NV_RAY_TRACING_VALIDATION_SPEC_VERSION`](#nv_ray_tracing_validation_spec_version)
- [`NV_REPRESENTATIVE_FRAGMENT_TEST_NAME`](#nv_representative_fragment_test_name)
- [`NV_REPRESENTATIVE_FRAGMENT_TEST_SPEC_VERSION`](#nv_representative_fragment_test_spec_version)
- [`NV_SAMPLE_MASK_OVERRIDE_COVERAGE_NAME`](#nv_sample_mask_override_coverage_name)
- [`NV_SAMPLE_MASK_OVERRIDE_COVERAGE_SPEC_VERSION`](#nv_sample_mask_override_coverage_spec_version)
- [`NV_SCISSOR_EXCLUSIVE_NAME`](#nv_scissor_exclusive_name)
- [`NV_SCISSOR_EXCLUSIVE_SPEC_VERSION`](#nv_scissor_exclusive_spec_version)
- [`NV_SHADER_ATOMIC_FLOAT16_VECTOR_NAME`](#nv_shader_atomic_float16_vector_name)
- [`NV_SHADER_ATOMIC_FLOAT16_VECTOR_SPEC_VERSION`](#nv_shader_atomic_float16_vector_spec_version)
- [`NV_SHADER_IMAGE_FOOTPRINT_NAME`](#nv_shader_image_footprint_name)
- [`NV_SHADER_IMAGE_FOOTPRINT_SPEC_VERSION`](#nv_shader_image_footprint_spec_version)
- [`NV_SHADER_SM_BUILTINS_NAME`](#nv_shader_sm_builtins_name)
- [`NV_SHADER_SM_BUILTINS_SPEC_VERSION`](#nv_shader_sm_builtins_spec_version)
- [`NV_SHADER_SUBGROUP_PARTITIONED_NAME`](#nv_shader_subgroup_partitioned_name)
- [`NV_SHADER_SUBGROUP_PARTITIONED_SPEC_VERSION`](#nv_shader_subgroup_partitioned_spec_version)
- [`NV_SHADING_RATE_IMAGE_NAME`](#nv_shading_rate_image_name)
- [`NV_SHADING_RATE_IMAGE_SPEC_VERSION`](#nv_shading_rate_image_spec_version)
- [`NV_VIEWPORT_ARRAY2_NAME`](#nv_viewport_array2_name)
- [`NV_VIEWPORT_ARRAY2_SPEC_VERSION`](#nv_viewport_array2_spec_version)
- [`NV_VIEWPORT_SWIZZLE_NAME`](#nv_viewport_swizzle_name)
- [`NV_VIEWPORT_SWIZZLE_SPEC_VERSION`](#nv_viewport_swizzle_spec_version)
- [`NV_WIN32_KEYED_MUTEX_NAME`](#nv_win32_keyed_mutex_name)
- [`NV_WIN32_KEYED_MUTEX_SPEC_VERSION`](#nv_win32_keyed_mutex_spec_version)
- [`QCOM_FILTER_CUBIC_CLAMP_NAME`](#qcom_filter_cubic_clamp_name)
- [`QCOM_FILTER_CUBIC_CLAMP_SPEC_VERSION`](#qcom_filter_cubic_clamp_spec_version)
- [`QCOM_FILTER_CUBIC_WEIGHTS_NAME`](#qcom_filter_cubic_weights_name)
- [`QCOM_FILTER_CUBIC_WEIGHTS_SPEC_VERSION`](#qcom_filter_cubic_weights_spec_version)
- [`QCOM_FRAGMENT_DENSITY_MAP_OFFSET_NAME`](#qcom_fragment_density_map_offset_name)
- [`QCOM_FRAGMENT_DENSITY_MAP_OFFSET_SPEC_VERSION`](#qcom_fragment_density_map_offset_spec_version)
- [`QCOM_IMAGE_PROCESSING2_NAME`](#qcom_image_processing2_name)
- [`QCOM_IMAGE_PROCESSING2_SPEC_VERSION`](#qcom_image_processing2_spec_version)
- [`QCOM_IMAGE_PROCESSING_NAME`](#qcom_image_processing_name)
- [`QCOM_IMAGE_PROCESSING_SPEC_VERSION`](#qcom_image_processing_spec_version)
- [`QCOM_MULTIVIEW_PER_VIEW_RENDER_AREAS_NAME`](#qcom_multiview_per_view_render_areas_name)
- [`QCOM_MULTIVIEW_PER_VIEW_RENDER_AREAS_SPEC_VERSION`](#qcom_multiview_per_view_render_areas_spec_version)
- [`QCOM_MULTIVIEW_PER_VIEW_VIEWPORTS_NAME`](#qcom_multiview_per_view_viewports_name)
- [`QCOM_MULTIVIEW_PER_VIEW_VIEWPORTS_SPEC_VERSION`](#qcom_multiview_per_view_viewports_spec_version)
- [`QCOM_RENDER_PASS_SHADER_RESOLVE_NAME`](#qcom_render_pass_shader_resolve_name)
- [`QCOM_RENDER_PASS_SHADER_RESOLVE_SPEC_VERSION`](#qcom_render_pass_shader_resolve_spec_version)
- [`QCOM_RENDER_PASS_STORE_OPS_NAME`](#qcom_render_pass_store_ops_name)
- [`QCOM_RENDER_PASS_STORE_OPS_SPEC_VERSION`](#qcom_render_pass_store_ops_spec_version)
- [`QCOM_RENDER_PASS_TRANSFORM_NAME`](#qcom_render_pass_transform_name)
- [`QCOM_RENDER_PASS_TRANSFORM_SPEC_VERSION`](#qcom_render_pass_transform_spec_version)
- [`QCOM_ROTATED_COPY_COMMANDS_NAME`](#qcom_rotated_copy_commands_name)
- [`QCOM_ROTATED_COPY_COMMANDS_SPEC_VERSION`](#qcom_rotated_copy_commands_spec_version)
- [`QCOM_TILE_PROPERTIES_NAME`](#qcom_tile_properties_name)
- [`QCOM_TILE_PROPERTIES_SPEC_VERSION`](#qcom_tile_properties_spec_version)
- [`QCOM_YCBCR_DEGAMMA_NAME`](#qcom_ycbcr_degamma_name)
- [`QCOM_YCBCR_DEGAMMA_SPEC_VERSION`](#qcom_ycbcr_degamma_spec_version)
- [`QNX_EXTERNAL_MEMORY_SCREEN_BUFFER_NAME`](#qnx_external_memory_screen_buffer_name)
- [`QNX_EXTERNAL_MEMORY_SCREEN_BUFFER_SPEC_VERSION`](#qnx_external_memory_screen_buffer_spec_version)
- [`QNX_SCREEN_SURFACE_NAME`](#qnx_screen_surface_name)
- [`QNX_SCREEN_SURFACE_SPEC_VERSION`](#qnx_screen_surface_spec_version)
- [`SEC_AMIGO_PROFILING_NAME`](#sec_amigo_profiling_name)
- [`SEC_AMIGO_PROFILING_SPEC_VERSION`](#sec_amigo_profiling_spec_version)
- [`VALVE_DESCRIPTOR_SET_HOST_MAPPING_NAME`](#valve_descriptor_set_host_mapping_name)
- [`VALVE_DESCRIPTOR_SET_HOST_MAPPING_SPEC_VERSION`](#valve_descriptor_set_host_mapping_spec_version)
- [`VALVE_MUTABLE_DESCRIPTOR_TYPE_NAME`](#valve_mutable_descriptor_type_name)
- [`VALVE_MUTABLE_DESCRIPTOR_TYPE_SPEC_VERSION`](#valve_mutable_descriptor_type_spec_version)

**Type Aliases**

- [`PFN_vkAcquireDrmDisplayEXT`](#pfn_vkacquiredrmdisplayext)
- [`PFN_vkAcquireFullScreenExclusiveModeEXT`](#pfn_vkacquirefullscreenexclusivemodeext)
- [`PFN_vkAcquireImageANDROID`](#pfn_vkacquireimageandroid)
- [`PFN_vkAcquireNextImage2KHR`](#pfn_vkacquirenextimage2khr)
- [`PFN_vkAcquireNextImageKHR`](#pfn_vkacquirenextimagekhr)
- [`PFN_vkAcquirePerformanceConfigurationINTEL`](#pfn_vkacquireperformanceconfigurationintel)
- [`PFN_vkAcquireProfilingLockKHR`](#pfn_vkacquireprofilinglockkhr)
- [`PFN_vkAcquireWinrtDisplayNV`](#pfn_vkacquirewinrtdisplaynv)
- [`PFN_vkAcquireXlibDisplayEXT`](#pfn_vkacquirexlibdisplayext)
- [`PFN_vkBindAccelerationStructureMemoryNV`](#pfn_vkbindaccelerationstructurememorynv)
- [`PFN_vkBindBufferMemory2`](#pfn_vkbindbuffermemory2)
- [`PFN_vkBindImageMemory2`](#pfn_vkbindimagememory2)
- [`PFN_vkBindOpticalFlowSessionImageNV`](#pfn_vkbindopticalflowsessionimagenv)
- [`PFN_vkBindVideoSessionMemoryKHR`](#pfn_vkbindvideosessionmemorykhr)
- [`PFN_vkBuildAccelerationStructuresKHR`](#pfn_vkbuildaccelerationstructureskhr)
- [`PFN_vkBuildMicromapsEXT`](#pfn_vkbuildmicromapsext)
- [`PFN_vkCmdBeginConditionalRenderingEXT`](#pfn_vkcmdbeginconditionalrenderingext)
- [`PFN_vkCmdBeginDebugUtilsLabelEXT`](#pfn_vkcmdbegindebugutilslabelext)
- [`PFN_vkCmdBeginQueryIndexedEXT`](#pfn_vkcmdbeginqueryindexedext)
- [`PFN_vkCmdBeginRenderPass2`](#pfn_vkcmdbeginrenderpass2)
- [`PFN_vkCmdBeginRendering`](#pfn_vkcmdbeginrendering)
- [`PFN_vkCmdBeginTransformFeedbackEXT`](#pfn_vkcmdbegintransformfeedbackext)
- [`PFN_vkCmdBeginVideoCodingKHR`](#pfn_vkcmdbeginvideocodingkhr)
- [`PFN_vkCmdBindDescriptorBufferEmbeddedSamplers2EXT`](#pfn_vkcmdbinddescriptorbufferembeddedsamplers2ext)
- [`PFN_vkCmdBindDescriptorBufferEmbeddedSamplersEXT`](#pfn_vkcmdbinddescriptorbufferembeddedsamplersext)
- [`PFN_vkCmdBindDescriptorBuffersEXT`](#pfn_vkcmdbinddescriptorbuffersext)
- [`PFN_vkCmdBindDescriptorSets2KHR`](#pfn_vkcmdbinddescriptorsets2khr)
- [`PFN_vkCmdBindIndexBuffer2KHR`](#pfn_vkcmdbindindexbuffer2khr)
- [`PFN_vkCmdBindInvocationMaskHUAWEI`](#pfn_vkcmdbindinvocationmaskhuawei)
- [`PFN_vkCmdBindPipelineShaderGroupNV`](#pfn_vkcmdbindpipelineshadergroupnv)
- [`PFN_vkCmdBindShadersEXT`](#pfn_vkcmdbindshadersext)
- [`PFN_vkCmdBindShadingRateImageNV`](#pfn_vkcmdbindshadingrateimagenv)
- [`PFN_vkCmdBindTransformFeedbackBuffersEXT`](#pfn_vkcmdbindtransformfeedbackbuffersext)
- [`PFN_vkCmdBindVertexBuffers2`](#pfn_vkcmdbindvertexbuffers2)
- [`PFN_vkCmdBlitImage2`](#pfn_vkcmdblitimage2)
- [`PFN_vkCmdBuildAccelerationStructureNV`](#pfn_vkcmdbuildaccelerationstructurenv)
- [`PFN_vkCmdBuildAccelerationStructuresIndirectKHR`](#pfn_vkcmdbuildaccelerationstructuresindirectkhr)
- [`PFN_vkCmdBuildAccelerationStructuresKHR`](#pfn_vkcmdbuildaccelerationstructureskhr)
- [`PFN_vkCmdBuildMicromapsEXT`](#pfn_vkcmdbuildmicromapsext)
- [`PFN_vkCmdControlVideoCodingKHR`](#pfn_vkcmdcontrolvideocodingkhr)
- [`PFN_vkCmdCopyAccelerationStructureKHR`](#pfn_vkcmdcopyaccelerationstructurekhr)
- [`PFN_vkCmdCopyAccelerationStructureNV`](#pfn_vkcmdcopyaccelerationstructurenv)
- [`PFN_vkCmdCopyAccelerationStructureToMemoryKHR`](#pfn_vkcmdcopyaccelerationstructuretomemorykhr)
- [`PFN_vkCmdCopyBuffer2`](#pfn_vkcmdcopybuffer2)
- [`PFN_vkCmdCopyBufferToImage2`](#pfn_vkcmdcopybuffertoimage2)
- [`PFN_vkCmdCopyImage2`](#pfn_vkcmdcopyimage2)
- [`PFN_vkCmdCopyImageToBuffer2`](#pfn_vkcmdcopyimagetobuffer2)
- [`PFN_vkCmdCopyMemoryIndirectNV`](#pfn_vkcmdcopymemoryindirectnv)
- [`PFN_vkCmdCopyMemoryToAccelerationStructureKHR`](#pfn_vkcmdcopymemorytoaccelerationstructurekhr)
- [`PFN_vkCmdCopyMemoryToImageIndirectNV`](#pfn_vkcmdcopymemorytoimageindirectnv)
- [`PFN_vkCmdCopyMemoryToMicromapEXT`](#pfn_vkcmdcopymemorytomicromapext)
- [`PFN_vkCmdCopyMicromapEXT`](#pfn_vkcmdcopymicromapext)
- [`PFN_vkCmdCopyMicromapToMemoryEXT`](#pfn_vkcmdcopymicromaptomemoryext)
- [`PFN_vkCmdCuLaunchKernelNVX`](#pfn_vkcmdculaunchkernelnvx)
- [`PFN_vkCmdCudaLaunchKernelNV`](#pfn_vkcmdcudalaunchkernelnv)
- [`PFN_vkCmdDebugMarkerBeginEXT`](#pfn_vkcmddebugmarkerbeginext)
- [`PFN_vkCmdDebugMarkerEndEXT`](#pfn_vkcmddebugmarkerendext)
- [`PFN_vkCmdDebugMarkerInsertEXT`](#pfn_vkcmddebugmarkerinsertext)
- [`PFN_vkCmdDecodeVideoKHR`](#pfn_vkcmddecodevideokhr)
- [`PFN_vkCmdDecompressMemoryIndirectCountNV`](#pfn_vkcmddecompressmemoryindirectcountnv)
- [`PFN_vkCmdDecompressMemoryNV`](#pfn_vkcmddecompressmemorynv)
- [`PFN_vkCmdDispatchBase`](#pfn_vkcmddispatchbase)
- [`PFN_vkCmdDispatchGraphAMDX`](#pfn_vkcmddispatchgraphamdx)
- [`PFN_vkCmdDispatchGraphIndirectAMDX`](#pfn_vkcmddispatchgraphindirectamdx)
- [`PFN_vkCmdDispatchGraphIndirectCountAMDX`](#pfn_vkcmddispatchgraphindirectcountamdx)
- [`PFN_vkCmdDrawClusterHUAWEI`](#pfn_vkcmddrawclusterhuawei)
- [`PFN_vkCmdDrawClusterIndirectHUAWEI`](#pfn_vkcmddrawclusterindirecthuawei)
- [`PFN_vkCmdDrawIndexedIndirectCount`](#pfn_vkcmddrawindexedindirectcount)
- [`PFN_vkCmdDrawIndirectByteCountEXT`](#pfn_vkcmddrawindirectbytecountext)
- [`PFN_vkCmdDrawIndirectCount`](#pfn_vkcmddrawindirectcount)
- [`PFN_vkCmdDrawMeshTasksEXT`](#pfn_vkcmddrawmeshtasksext)
- [`PFN_vkCmdDrawMeshTasksIndirectCountEXT`](#pfn_vkcmddrawmeshtasksindirectcountext)
- [`PFN_vkCmdDrawMeshTasksIndirectCountNV`](#pfn_vkcmddrawmeshtasksindirectcountnv)
- [`PFN_vkCmdDrawMeshTasksIndirectEXT`](#pfn_vkcmddrawmeshtasksindirectext)
- [`PFN_vkCmdDrawMeshTasksIndirectNV`](#pfn_vkcmddrawmeshtasksindirectnv)
- [`PFN_vkCmdDrawMeshTasksNV`](#pfn_vkcmddrawmeshtasksnv)
- [`PFN_vkCmdDrawMultiEXT`](#pfn_vkcmddrawmultiext)
- [`PFN_vkCmdDrawMultiIndexedEXT`](#pfn_vkcmddrawmultiindexedext)
- [`PFN_vkCmdEncodeVideoKHR`](#pfn_vkcmdencodevideokhr)
- [`PFN_vkCmdEndConditionalRenderingEXT`](#pfn_vkcmdendconditionalrenderingext)
- [`PFN_vkCmdEndDebugUtilsLabelEXT`](#pfn_vkcmdenddebugutilslabelext)
- [`PFN_vkCmdEndQueryIndexedEXT`](#pfn_vkcmdendqueryindexedext)
- [`PFN_vkCmdEndRenderPass2`](#pfn_vkcmdendrenderpass2)
- [`PFN_vkCmdEndRendering`](#pfn_vkcmdendrendering)
- [`PFN_vkCmdEndTransformFeedbackEXT`](#pfn_vkcmdendtransformfeedbackext)
- [`PFN_vkCmdEndVideoCodingKHR`](#pfn_vkcmdendvideocodingkhr)
- [`PFN_vkCmdExecuteGeneratedCommandsNV`](#pfn_vkcmdexecutegeneratedcommandsnv)
- [`PFN_vkCmdInitializeGraphScratchMemoryAMDX`](#pfn_vkcmdinitializegraphscratchmemoryamdx)
- [`PFN_vkCmdInsertDebugUtilsLabelEXT`](#pfn_vkcmdinsertdebugutilslabelext)
- [`PFN_vkCmdNextSubpass2`](#pfn_vkcmdnextsubpass2)
- [`PFN_vkCmdOpticalFlowExecuteNV`](#pfn_vkcmdopticalflowexecutenv)
- [`PFN_vkCmdPipelineBarrier2`](#pfn_vkcmdpipelinebarrier2)
- [`PFN_vkCmdPreprocessGeneratedCommandsNV`](#pfn_vkcmdpreprocessgeneratedcommandsnv)
- [`PFN_vkCmdPushConstants2KHR`](#pfn_vkcmdpushconstants2khr)
- [`PFN_vkCmdPushDescriptorSet2KHR`](#pfn_vkcmdpushdescriptorset2khr)
- [`PFN_vkCmdPushDescriptorSetKHR`](#pfn_vkcmdpushdescriptorsetkhr)
- [`PFN_vkCmdPushDescriptorSetWithTemplate2KHR`](#pfn_vkcmdpushdescriptorsetwithtemplate2khr)
- [`PFN_vkCmdPushDescriptorSetWithTemplateKHR`](#pfn_vkcmdpushdescriptorsetwithtemplatekhr)
- [`PFN_vkCmdResetEvent2`](#pfn_vkcmdresetevent2)
- [`PFN_vkCmdResolveImage2`](#pfn_vkcmdresolveimage2)
- [`PFN_vkCmdSetAlphaToCoverageEnableEXT`](#pfn_vkcmdsetalphatocoverageenableext)
- [`PFN_vkCmdSetAlphaToOneEnableEXT`](#pfn_vkcmdsetalphatooneenableext)
- [`PFN_vkCmdSetAttachmentFeedbackLoopEnableEXT`](#pfn_vkcmdsetattachmentfeedbackloopenableext)
- [`PFN_vkCmdSetCheckpointNV`](#pfn_vkcmdsetcheckpointnv)
- [`PFN_vkCmdSetCoarseSampleOrderNV`](#pfn_vkcmdsetcoarsesampleordernv)
- [`PFN_vkCmdSetColorBlendAdvancedEXT`](#pfn_vkcmdsetcolorblendadvancedext)
- [`PFN_vkCmdSetColorBlendEnableEXT`](#pfn_vkcmdsetcolorblendenableext)
- [`PFN_vkCmdSetColorBlendEquationEXT`](#pfn_vkcmdsetcolorblendequationext)
- [`PFN_vkCmdSetColorWriteEnableEXT`](#pfn_vkcmdsetcolorwriteenableext)
- [`PFN_vkCmdSetColorWriteMaskEXT`](#pfn_vkcmdsetcolorwritemaskext)
- [`PFN_vkCmdSetConservativeRasterizationModeEXT`](#pfn_vkcmdsetconservativerasterizationmodeext)
- [`PFN_vkCmdSetCoverageModulationModeNV`](#pfn_vkcmdsetcoveragemodulationmodenv)
- [`PFN_vkCmdSetCoverageModulationTableEnableNV`](#pfn_vkcmdsetcoveragemodulationtableenablenv)
- [`PFN_vkCmdSetCoverageModulationTableNV`](#pfn_vkcmdsetcoveragemodulationtablenv)
- [`PFN_vkCmdSetCoverageReductionModeNV`](#pfn_vkcmdsetcoveragereductionmodenv)
- [`PFN_vkCmdSetCoverageToColorEnableNV`](#pfn_vkcmdsetcoveragetocolorenablenv)
- [`PFN_vkCmdSetCoverageToColorLocationNV`](#pfn_vkcmdsetcoveragetocolorlocationnv)
- [`PFN_vkCmdSetCullMode`](#pfn_vkcmdsetcullmode)
- [`PFN_vkCmdSetDepthBias2EXT`](#pfn_vkcmdsetdepthbias2ext)
- [`PFN_vkCmdSetDepthBiasEnable`](#pfn_vkcmdsetdepthbiasenable)
- [`PFN_vkCmdSetDepthBoundsTestEnable`](#pfn_vkcmdsetdepthboundstestenable)
- [`PFN_vkCmdSetDepthClampEnableEXT`](#pfn_vkcmdsetdepthclampenableext)
- [`PFN_vkCmdSetDepthClipEnableEXT`](#pfn_vkcmdsetdepthclipenableext)
- [`PFN_vkCmdSetDepthClipNegativeOneToOneEXT`](#pfn_vkcmdsetdepthclipnegativeonetooneext)
- [`PFN_vkCmdSetDepthCompareOp`](#pfn_vkcmdsetdepthcompareop)
- [`PFN_vkCmdSetDepthTestEnable`](#pfn_vkcmdsetdepthtestenable)
- [`PFN_vkCmdSetDepthWriteEnable`](#pfn_vkcmdsetdepthwriteenable)
- [`PFN_vkCmdSetDescriptorBufferOffsets2EXT`](#pfn_vkcmdsetdescriptorbufferoffsets2ext)
- [`PFN_vkCmdSetDescriptorBufferOffsetsEXT`](#pfn_vkcmdsetdescriptorbufferoffsetsext)
- [`PFN_vkCmdSetDeviceMask`](#pfn_vkcmdsetdevicemask)
- [`PFN_vkCmdSetDiscardRectangleEXT`](#pfn_vkcmdsetdiscardrectangleext)
- [`PFN_vkCmdSetDiscardRectangleEnableEXT`](#pfn_vkcmdsetdiscardrectangleenableext)
- [`PFN_vkCmdSetDiscardRectangleModeEXT`](#pfn_vkcmdsetdiscardrectanglemodeext)
- [`PFN_vkCmdSetEvent2`](#pfn_vkcmdsetevent2)
- [`PFN_vkCmdSetExclusiveScissorEnableNV`](#pfn_vkcmdsetexclusivescissorenablenv)
- [`PFN_vkCmdSetExclusiveScissorNV`](#pfn_vkcmdsetexclusivescissornv)
- [`PFN_vkCmdSetExtraPrimitiveOverestimationSizeEXT`](#pfn_vkcmdsetextraprimitiveoverestimationsizeext)
- [`PFN_vkCmdSetFragmentShadingRateEnumNV`](#pfn_vkcmdsetfragmentshadingrateenumnv)
- [`PFN_vkCmdSetFragmentShadingRateKHR`](#pfn_vkcmdsetfragmentshadingratekhr)
- [`PFN_vkCmdSetFrontFace`](#pfn_vkcmdsetfrontface)
- [`PFN_vkCmdSetLineRasterizationModeEXT`](#pfn_vkcmdsetlinerasterizationmodeext)
- [`PFN_vkCmdSetLineStippleEnableEXT`](#pfn_vkcmdsetlinestippleenableext)
- [`PFN_vkCmdSetLineStippleKHR`](#pfn_vkcmdsetlinestipplekhr)
- [`PFN_vkCmdSetLogicOpEXT`](#pfn_vkcmdsetlogicopext)
- [`PFN_vkCmdSetLogicOpEnableEXT`](#pfn_vkcmdsetlogicopenableext)
- [`PFN_vkCmdSetPatchControlPointsEXT`](#pfn_vkcmdsetpatchcontrolpointsext)
- [`PFN_vkCmdSetPerformanceMarkerINTEL`](#pfn_vkcmdsetperformancemarkerintel)
- [`PFN_vkCmdSetPerformanceOverrideINTEL`](#pfn_vkcmdsetperformanceoverrideintel)
- [`PFN_vkCmdSetPerformanceStreamMarkerINTEL`](#pfn_vkcmdsetperformancestreammarkerintel)
- [`PFN_vkCmdSetPolygonModeEXT`](#pfn_vkcmdsetpolygonmodeext)
- [`PFN_vkCmdSetPrimitiveRestartEnable`](#pfn_vkcmdsetprimitiverestartenable)
- [`PFN_vkCmdSetPrimitiveTopology`](#pfn_vkcmdsetprimitivetopology)
- [`PFN_vkCmdSetProvokingVertexModeEXT`](#pfn_vkcmdsetprovokingvertexmodeext)
- [`PFN_vkCmdSetRasterizationSamplesEXT`](#pfn_vkcmdsetrasterizationsamplesext)
- [`PFN_vkCmdSetRasterizationStreamEXT`](#pfn_vkcmdsetrasterizationstreamext)
- [`PFN_vkCmdSetRasterizerDiscardEnable`](#pfn_vkcmdsetrasterizerdiscardenable)
- [`PFN_vkCmdSetRayTracingPipelineStackSizeKHR`](#pfn_vkcmdsetraytracingpipelinestacksizekhr)
- [`PFN_vkCmdSetRenderingAttachmentLocationsKHR`](#pfn_vkcmdsetrenderingattachmentlocationskhr)
- [`PFN_vkCmdSetRenderingInputAttachmentIndicesKHR`](#pfn_vkcmdsetrenderinginputattachmentindiceskhr)
- [`PFN_vkCmdSetRepresentativeFragmentTestEnableNV`](#pfn_vkcmdsetrepresentativefragmenttestenablenv)
- [`PFN_vkCmdSetSampleLocationsEXT`](#pfn_vkcmdsetsamplelocationsext)
- [`PFN_vkCmdSetSampleLocationsEnableEXT`](#pfn_vkcmdsetsamplelocationsenableext)
- [`PFN_vkCmdSetSampleMaskEXT`](#pfn_vkcmdsetsamplemaskext)
- [`PFN_vkCmdSetScissorWithCount`](#pfn_vkcmdsetscissorwithcount)
- [`PFN_vkCmdSetShadingRateImageEnableNV`](#pfn_vkcmdsetshadingrateimageenablenv)
- [`PFN_vkCmdSetStencilOp`](#pfn_vkcmdsetstencilop)
- [`PFN_vkCmdSetStencilTestEnable`](#pfn_vkcmdsetstenciltestenable)
- [`PFN_vkCmdSetTessellationDomainOriginEXT`](#pfn_vkcmdsettessellationdomainoriginext)
- [`PFN_vkCmdSetVertexInputEXT`](#pfn_vkcmdsetvertexinputext)
- [`PFN_vkCmdSetViewportShadingRatePaletteNV`](#pfn_vkcmdsetviewportshadingratepalettenv)
- [`PFN_vkCmdSetViewportSwizzleNV`](#pfn_vkcmdsetviewportswizzlenv)
- [`PFN_vkCmdSetViewportWScalingEnableNV`](#pfn_vkcmdsetviewportwscalingenablenv)
- [`PFN_vkCmdSetViewportWScalingNV`](#pfn_vkcmdsetviewportwscalingnv)
- [`PFN_vkCmdSetViewportWithCount`](#pfn_vkcmdsetviewportwithcount)
- [`PFN_vkCmdSubpassShadingHUAWEI`](#pfn_vkcmdsubpassshadinghuawei)
- [`PFN_vkCmdTraceRaysIndirect2KHR`](#pfn_vkcmdtraceraysindirect2khr)
- [`PFN_vkCmdTraceRaysIndirectKHR`](#pfn_vkcmdtraceraysindirectkhr)
- [`PFN_vkCmdTraceRaysKHR`](#pfn_vkcmdtracerayskhr)
- [`PFN_vkCmdTraceRaysNV`](#pfn_vkcmdtraceraysnv)
- [`PFN_vkCmdUpdatePipelineIndirectBufferNV`](#pfn_vkcmdupdatepipelineindirectbuffernv)
- [`PFN_vkCmdWaitEvents2`](#pfn_vkcmdwaitevents2)
- [`PFN_vkCmdWriteAccelerationStructuresPropertiesKHR`](#pfn_vkcmdwriteaccelerationstructurespropertieskhr)
- [`PFN_vkCmdWriteAccelerationStructuresPropertiesNV`](#pfn_vkcmdwriteaccelerationstructurespropertiesnv)
- [`PFN_vkCmdWriteBufferMarker2AMD`](#pfn_vkcmdwritebuffermarker2amd)
- [`PFN_vkCmdWriteBufferMarkerAMD`](#pfn_vkcmdwritebuffermarkeramd)
- [`PFN_vkCmdWriteMicromapsPropertiesEXT`](#pfn_vkcmdwritemicromapspropertiesext)
- [`PFN_vkCmdWriteTimestamp2`](#pfn_vkcmdwritetimestamp2)
- [`PFN_vkCompileDeferredNV`](#pfn_vkcompiledeferrednv)
- [`PFN_vkCopyAccelerationStructureKHR`](#pfn_vkcopyaccelerationstructurekhr)
- [`PFN_vkCopyAccelerationStructureToMemoryKHR`](#pfn_vkcopyaccelerationstructuretomemorykhr)
- [`PFN_vkCopyImageToImageEXT`](#pfn_vkcopyimagetoimageext)
- [`PFN_vkCopyImageToMemoryEXT`](#pfn_vkcopyimagetomemoryext)
- [`PFN_vkCopyMemoryToAccelerationStructureKHR`](#pfn_vkcopymemorytoaccelerationstructurekhr)
- [`PFN_vkCopyMemoryToImageEXT`](#pfn_vkcopymemorytoimageext)
- [`PFN_vkCopyMemoryToMicromapEXT`](#pfn_vkcopymemorytomicromapext)
- [`PFN_vkCopyMicromapEXT`](#pfn_vkcopymicromapext)
- [`PFN_vkCopyMicromapToMemoryEXT`](#pfn_vkcopymicromaptomemoryext)
- [`PFN_vkCreateAccelerationStructureKHR`](#pfn_vkcreateaccelerationstructurekhr)
- [`PFN_vkCreateAccelerationStructureNV`](#pfn_vkcreateaccelerationstructurenv)
- [`PFN_vkCreateAndroidSurfaceKHR`](#pfn_vkcreateandroidsurfacekhr)
- [`PFN_vkCreateBufferCollectionFUCHSIA`](#pfn_vkcreatebuffercollectionfuchsia)
- [`PFN_vkCreateCuFunctionNVX`](#pfn_vkcreatecufunctionnvx)
- [`PFN_vkCreateCuModuleNVX`](#pfn_vkcreatecumodulenvx)
- [`PFN_vkCreateCudaFunctionNV`](#pfn_vkcreatecudafunctionnv)
- [`PFN_vkCreateCudaModuleNV`](#pfn_vkcreatecudamodulenv)
- [`PFN_vkCreateDebugReportCallbackEXT`](#pfn_vkcreatedebugreportcallbackext)
- [`PFN_vkCreateDebugUtilsMessengerEXT`](#pfn_vkcreatedebugutilsmessengerext)
- [`PFN_vkCreateDeferredOperationKHR`](#pfn_vkcreatedeferredoperationkhr)
- [`PFN_vkCreateDescriptorUpdateTemplate`](#pfn_vkcreatedescriptorupdatetemplate)
- [`PFN_vkCreateDirectFBSurfaceEXT`](#pfn_vkcreatedirectfbsurfaceext)
- [`PFN_vkCreateDisplayModeKHR`](#pfn_vkcreatedisplaymodekhr)
- [`PFN_vkCreateDisplayPlaneSurfaceKHR`](#pfn_vkcreatedisplayplanesurfacekhr)
- [`PFN_vkCreateExecutionGraphPipelinesAMDX`](#pfn_vkcreateexecutiongraphpipelinesamdx)
- [`PFN_vkCreateHeadlessSurfaceEXT`](#pfn_vkcreateheadlesssurfaceext)
- [`PFN_vkCreateIOSSurfaceMVK`](#pfn_vkcreateiossurfacemvk)
- [`PFN_vkCreateImagePipeSurfaceFUCHSIA`](#pfn_vkcreateimagepipesurfacefuchsia)
- [`PFN_vkCreateIndirectCommandsLayoutNV`](#pfn_vkcreateindirectcommandslayoutnv)
- [`PFN_vkCreateMacOSSurfaceMVK`](#pfn_vkcreatemacossurfacemvk)
- [`PFN_vkCreateMetalSurfaceEXT`](#pfn_vkcreatemetalsurfaceext)
- [`PFN_vkCreateMicromapEXT`](#pfn_vkcreatemicromapext)
- [`PFN_vkCreateOpticalFlowSessionNV`](#pfn_vkcreateopticalflowsessionnv)
- [`PFN_vkCreatePrivateDataSlot`](#pfn_vkcreateprivatedataslot)
- [`PFN_vkCreateRayTracingPipelinesKHR`](#pfn_vkcreateraytracingpipelineskhr)
- [`PFN_vkCreateRayTracingPipelinesNV`](#pfn_vkcreateraytracingpipelinesnv)
- [`PFN_vkCreateRenderPass2`](#pfn_vkcreaterenderpass2)
- [`PFN_vkCreateSamplerYcbcrConversion`](#pfn_vkcreatesamplerycbcrconversion)
- [`PFN_vkCreateScreenSurfaceQNX`](#pfn_vkcreatescreensurfaceqnx)
- [`PFN_vkCreateShadersEXT`](#pfn_vkcreateshadersext)
- [`PFN_vkCreateSharedSwapchainsKHR`](#pfn_vkcreatesharedswapchainskhr)
- [`PFN_vkCreateStreamDescriptorSurfaceGGP`](#pfn_vkcreatestreamdescriptorsurfaceggp)
- [`PFN_vkCreateSwapchainKHR`](#pfn_vkcreateswapchainkhr)
- [`PFN_vkCreateValidationCacheEXT`](#pfn_vkcreatevalidationcacheext)
- [`PFN_vkCreateViSurfaceNN`](#pfn_vkcreatevisurfacenn)
- [`PFN_vkCreateVideoSessionKHR`](#pfn_vkcreatevideosessionkhr)
- [`PFN_vkCreateVideoSessionParametersKHR`](#pfn_vkcreatevideosessionparameterskhr)
- [`PFN_vkCreateWaylandSurfaceKHR`](#pfn_vkcreatewaylandsurfacekhr)
- [`PFN_vkCreateWin32SurfaceKHR`](#pfn_vkcreatewin32surfacekhr)
- [`PFN_vkCreateXcbSurfaceKHR`](#pfn_vkcreatexcbsurfacekhr)
- [`PFN_vkCreateXlibSurfaceKHR`](#pfn_vkcreatexlibsurfacekhr)
- [`PFN_vkDebugMarkerSetObjectNameEXT`](#pfn_vkdebugmarkersetobjectnameext)
- [`PFN_vkDebugMarkerSetObjectTagEXT`](#pfn_vkdebugmarkersetobjecttagext)
- [`PFN_vkDebugReportMessageEXT`](#pfn_vkdebugreportmessageext)
- [`PFN_vkDeferredOperationJoinKHR`](#pfn_vkdeferredoperationjoinkhr)
- [`PFN_vkDestroyAccelerationStructureKHR`](#pfn_vkdestroyaccelerationstructurekhr)
- [`PFN_vkDestroyAccelerationStructureNV`](#pfn_vkdestroyaccelerationstructurenv)
- [`PFN_vkDestroyBufferCollectionFUCHSIA`](#pfn_vkdestroybuffercollectionfuchsia)
- [`PFN_vkDestroyCuFunctionNVX`](#pfn_vkdestroycufunctionnvx)
- [`PFN_vkDestroyCuModuleNVX`](#pfn_vkdestroycumodulenvx)
- [`PFN_vkDestroyCudaFunctionNV`](#pfn_vkdestroycudafunctionnv)
- [`PFN_vkDestroyCudaModuleNV`](#pfn_vkdestroycudamodulenv)
- [`PFN_vkDestroyDebugReportCallbackEXT`](#pfn_vkdestroydebugreportcallbackext)
- [`PFN_vkDestroyDebugUtilsMessengerEXT`](#pfn_vkdestroydebugutilsmessengerext)
- [`PFN_vkDestroyDeferredOperationKHR`](#pfn_vkdestroydeferredoperationkhr)
- [`PFN_vkDestroyDescriptorUpdateTemplate`](#pfn_vkdestroydescriptorupdatetemplate)
- [`PFN_vkDestroyIndirectCommandsLayoutNV`](#pfn_vkdestroyindirectcommandslayoutnv)
- [`PFN_vkDestroyMicromapEXT`](#pfn_vkdestroymicromapext)
- [`PFN_vkDestroyOpticalFlowSessionNV`](#pfn_vkdestroyopticalflowsessionnv)
- [`PFN_vkDestroyPrivateDataSlot`](#pfn_vkdestroyprivatedataslot)
- [`PFN_vkDestroySamplerYcbcrConversion`](#pfn_vkdestroysamplerycbcrconversion)
- [`PFN_vkDestroyShaderEXT`](#pfn_vkdestroyshaderext)
- [`PFN_vkDestroySurfaceKHR`](#pfn_vkdestroysurfacekhr)
- [`PFN_vkDestroySwapchainKHR`](#pfn_vkdestroyswapchainkhr)
- [`PFN_vkDestroyValidationCacheEXT`](#pfn_vkdestroyvalidationcacheext)
- [`PFN_vkDestroyVideoSessionKHR`](#pfn_vkdestroyvideosessionkhr)
- [`PFN_vkDestroyVideoSessionParametersKHR`](#pfn_vkdestroyvideosessionparameterskhr)
- [`PFN_vkDisplayPowerControlEXT`](#pfn_vkdisplaypowercontrolext)
- [`PFN_vkEnumeratePhysicalDeviceGroups`](#pfn_vkenumeratephysicaldevicegroups)
- [`PFN_vkEnumeratePhysicalDeviceQueueFamilyPerformanceQueryCountersKHR`](#pfn_vkenumeratephysicaldevicequeuefamilyperformancequerycounterskhr)
- [`PFN_vkExportMetalObjectsEXT`](#pfn_vkexportmetalobjectsext)
- [`PFN_vkGetAccelerationStructureBuildSizesKHR`](#pfn_vkgetaccelerationstructurebuildsizeskhr)
- [`PFN_vkGetAccelerationStructureDeviceAddressKHR`](#pfn_vkgetaccelerationstructuredeviceaddresskhr)
- [`PFN_vkGetAccelerationStructureHandleNV`](#pfn_vkgetaccelerationstructurehandlenv)
- [`PFN_vkGetAccelerationStructureMemoryRequirementsNV`](#pfn_vkgetaccelerationstructurememoryrequirementsnv)
- [`PFN_vkGetAccelerationStructureOpaqueCaptureDescriptorDataEXT`](#pfn_vkgetaccelerationstructureopaquecapturedescriptordataext)
- [`PFN_vkGetAndroidHardwareBufferPropertiesANDROID`](#pfn_vkgetandroidhardwarebufferpropertiesandroid)
- [`PFN_vkGetBufferCollectionPropertiesFUCHSIA`](#pfn_vkgetbuffercollectionpropertiesfuchsia)
- [`PFN_vkGetBufferDeviceAddress`](#pfn_vkgetbufferdeviceaddress)
- [`PFN_vkGetBufferMemoryRequirements2`](#pfn_vkgetbuffermemoryrequirements2)
- [`PFN_vkGetBufferOpaqueCaptureAddress`](#pfn_vkgetbufferopaquecaptureaddress)
- [`PFN_vkGetBufferOpaqueCaptureDescriptorDataEXT`](#pfn_vkgetbufferopaquecapturedescriptordataext)
- [`PFN_vkGetCalibratedTimestampsKHR`](#pfn_vkgetcalibratedtimestampskhr)
- [`PFN_vkGetCudaModuleCacheNV`](#pfn_vkgetcudamodulecachenv)
- [`PFN_vkGetDeferredOperationMaxConcurrencyKHR`](#pfn_vkgetdeferredoperationmaxconcurrencykhr)
- [`PFN_vkGetDeferredOperationResultKHR`](#pfn_vkgetdeferredoperationresultkhr)
- [`PFN_vkGetDescriptorEXT`](#pfn_vkgetdescriptorext)
- [`PFN_vkGetDescriptorSetHostMappingVALVE`](#pfn_vkgetdescriptorsethostmappingvalve)
- [`PFN_vkGetDescriptorSetLayoutBindingOffsetEXT`](#pfn_vkgetdescriptorsetlayoutbindingoffsetext)
- [`PFN_vkGetDescriptorSetLayoutHostMappingInfoVALVE`](#pfn_vkgetdescriptorsetlayouthostmappinginfovalve)
- [`PFN_vkGetDescriptorSetLayoutSizeEXT`](#pfn_vkgetdescriptorsetlayoutsizeext)
- [`PFN_vkGetDescriptorSetLayoutSupport`](#pfn_vkgetdescriptorsetlayoutsupport)
- [`PFN_vkGetDeviceAccelerationStructureCompatibilityKHR`](#pfn_vkgetdeviceaccelerationstructurecompatibilitykhr)
- [`PFN_vkGetDeviceBufferMemoryRequirements`](#pfn_vkgetdevicebuffermemoryrequirements)
- [`PFN_vkGetDeviceFaultInfoEXT`](#pfn_vkgetdevicefaultinfoext)
- [`PFN_vkGetDeviceGroupPeerMemoryFeatures`](#pfn_vkgetdevicegrouppeermemoryfeatures)
- [`PFN_vkGetDeviceGroupPresentCapabilitiesKHR`](#pfn_vkgetdevicegrouppresentcapabilitieskhr)
- [`PFN_vkGetDeviceGroupSurfacePresentModes2EXT`](#pfn_vkgetdevicegroupsurfacepresentmodes2ext)
- [`PFN_vkGetDeviceGroupSurfacePresentModesKHR`](#pfn_vkgetdevicegroupsurfacepresentmodeskhr)
- [`PFN_vkGetDeviceImageMemoryRequirements`](#pfn_vkgetdeviceimagememoryrequirements)
- [`PFN_vkGetDeviceImageSparseMemoryRequirements`](#pfn_vkgetdeviceimagesparsememoryrequirements)
- [`PFN_vkGetDeviceImageSubresourceLayoutKHR`](#pfn_vkgetdeviceimagesubresourcelayoutkhr)
- [`PFN_vkGetDeviceMemoryOpaqueCaptureAddress`](#pfn_vkgetdevicememoryopaquecaptureaddress)
- [`PFN_vkGetDeviceMicromapCompatibilityEXT`](#pfn_vkgetdevicemicromapcompatibilityext)
- [`PFN_vkGetDeviceSubpassShadingMaxWorkgroupSizeHUAWEI`](#pfn_vkgetdevicesubpassshadingmaxworkgroupsizehuawei)
- [`PFN_vkGetDisplayModeProperties2KHR`](#pfn_vkgetdisplaymodeproperties2khr)
- [`PFN_vkGetDisplayModePropertiesKHR`](#pfn_vkgetdisplaymodepropertieskhr)
- [`PFN_vkGetDisplayPlaneCapabilities2KHR`](#pfn_vkgetdisplayplanecapabilities2khr)
- [`PFN_vkGetDisplayPlaneCapabilitiesKHR`](#pfn_vkgetdisplayplanecapabilitieskhr)
- [`PFN_vkGetDisplayPlaneSupportedDisplaysKHR`](#pfn_vkgetdisplayplanesupporteddisplayskhr)
- [`PFN_vkGetDrmDisplayEXT`](#pfn_vkgetdrmdisplayext)
- [`PFN_vkGetDynamicRenderingTilePropertiesQCOM`](#pfn_vkgetdynamicrenderingtilepropertiesqcom)
- [`PFN_vkGetEncodedVideoSessionParametersKHR`](#pfn_vkgetencodedvideosessionparameterskhr)
- [`PFN_vkGetExecutionGraphPipelineNodeIndexAMDX`](#pfn_vkgetexecutiongraphpipelinenodeindexamdx)
- [`PFN_vkGetExecutionGraphPipelineScratchSizeAMDX`](#pfn_vkgetexecutiongraphpipelinescratchsizeamdx)
- [`PFN_vkGetFenceFdKHR`](#pfn_vkgetfencefdkhr)
- [`PFN_vkGetFenceWin32HandleKHR`](#pfn_vkgetfencewin32handlekhr)
- [`PFN_vkGetFramebufferTilePropertiesQCOM`](#pfn_vkgetframebuffertilepropertiesqcom)
- [`PFN_vkGetGeneratedCommandsMemoryRequirementsNV`](#pfn_vkgetgeneratedcommandsmemoryrequirementsnv)
- [`PFN_vkGetImageDrmFormatModifierPropertiesEXT`](#pfn_vkgetimagedrmformatmodifierpropertiesext)
- [`PFN_vkGetImageMemoryRequirements2`](#pfn_vkgetimagememoryrequirements2)
- [`PFN_vkGetImageOpaqueCaptureDescriptorDataEXT`](#pfn_vkgetimageopaquecapturedescriptordataext)
- [`PFN_vkGetImageSparseMemoryRequirements2`](#pfn_vkgetimagesparsememoryrequirements2)
- [`PFN_vkGetImageSubresourceLayout2KHR`](#pfn_vkgetimagesubresourcelayout2khr)
- [`PFN_vkGetImageViewAddressNVX`](#pfn_vkgetimageviewaddressnvx)
- [`PFN_vkGetImageViewHandleNVX`](#pfn_vkgetimageviewhandlenvx)
- [`PFN_vkGetImageViewOpaqueCaptureDescriptorDataEXT`](#pfn_vkgetimageviewopaquecapturedescriptordataext)
- [`PFN_vkGetLatencyTimingsNV`](#pfn_vkgetlatencytimingsnv)
- [`PFN_vkGetMemoryAndroidHardwareBufferANDROID`](#pfn_vkgetmemoryandroidhardwarebufferandroid)
- [`PFN_vkGetMemoryFdKHR`](#pfn_vkgetmemoryfdkhr)
- [`PFN_vkGetMemoryFdPropertiesKHR`](#pfn_vkgetmemoryfdpropertieskhr)
- [`PFN_vkGetMemoryHostPointerPropertiesEXT`](#pfn_vkgetmemoryhostpointerpropertiesext)
- [`PFN_vkGetMemoryRemoteAddressNV`](#pfn_vkgetmemoryremoteaddressnv)
- [`PFN_vkGetMemoryWin32HandleKHR`](#pfn_vkgetmemorywin32handlekhr)
- [`PFN_vkGetMemoryWin32HandleNV`](#pfn_vkgetmemorywin32handlenv)
- [`PFN_vkGetMemoryWin32HandlePropertiesKHR`](#pfn_vkgetmemorywin32handlepropertieskhr)
- [`PFN_vkGetMemoryZirconHandleFUCHSIA`](#pfn_vkgetmemoryzirconhandlefuchsia)
- [`PFN_vkGetMemoryZirconHandlePropertiesFUCHSIA`](#pfn_vkgetmemoryzirconhandlepropertiesfuchsia)
- [`PFN_vkGetMicromapBuildSizesEXT`](#pfn_vkgetmicromapbuildsizesext)
- [`PFN_vkGetPastPresentationTimingGOOGLE`](#pfn_vkgetpastpresentationtiminggoogle)
- [`PFN_vkGetPerformanceParameterINTEL`](#pfn_vkgetperformanceparameterintel)
- [`PFN_vkGetPhysicalDeviceCalibrateableTimeDomainsKHR`](#pfn_vkgetphysicaldevicecalibrateabletimedomainskhr)
- [`PFN_vkGetPhysicalDeviceCooperativeMatrixPropertiesKHR`](#pfn_vkgetphysicaldevicecooperativematrixpropertieskhr)
- [`PFN_vkGetPhysicalDeviceCooperativeMatrixPropertiesNV`](#pfn_vkgetphysicaldevicecooperativematrixpropertiesnv)
- [`PFN_vkGetPhysicalDeviceDirectFBPresentationSupportEXT`](#pfn_vkgetphysicaldevicedirectfbpresentationsupportext)
- [`PFN_vkGetPhysicalDeviceDisplayPlaneProperties2KHR`](#pfn_vkgetphysicaldevicedisplayplaneproperties2khr)
- [`PFN_vkGetPhysicalDeviceDisplayPlanePropertiesKHR`](#pfn_vkgetphysicaldevicedisplayplanepropertieskhr)
- [`PFN_vkGetPhysicalDeviceDisplayProperties2KHR`](#pfn_vkgetphysicaldevicedisplayproperties2khr)
- [`PFN_vkGetPhysicalDeviceDisplayPropertiesKHR`](#pfn_vkgetphysicaldevicedisplaypropertieskhr)
- [`PFN_vkGetPhysicalDeviceExternalBufferProperties`](#pfn_vkgetphysicaldeviceexternalbufferproperties)
- [`PFN_vkGetPhysicalDeviceExternalFenceProperties`](#pfn_vkgetphysicaldeviceexternalfenceproperties)
- [`PFN_vkGetPhysicalDeviceExternalImageFormatPropertiesNV`](#pfn_vkgetphysicaldeviceexternalimageformatpropertiesnv)
- [`PFN_vkGetPhysicalDeviceExternalSemaphoreProperties`](#pfn_vkgetphysicaldeviceexternalsemaphoreproperties)
- [`PFN_vkGetPhysicalDeviceFeatures2`](#pfn_vkgetphysicaldevicefeatures2)
- [`PFN_vkGetPhysicalDeviceFormatProperties2`](#pfn_vkgetphysicaldeviceformatproperties2)
- [`PFN_vkGetPhysicalDeviceFragmentShadingRatesKHR`](#pfn_vkgetphysicaldevicefragmentshadingrateskhr)
- [`PFN_vkGetPhysicalDeviceImageFormatProperties2`](#pfn_vkgetphysicaldeviceimageformatproperties2)
- [`PFN_vkGetPhysicalDeviceMemoryProperties2`](#pfn_vkgetphysicaldevicememoryproperties2)
- [`PFN_vkGetPhysicalDeviceMultisamplePropertiesEXT`](#pfn_vkgetphysicaldevicemultisamplepropertiesext)
- [`PFN_vkGetPhysicalDeviceOpticalFlowImageFormatsNV`](#pfn_vkgetphysicaldeviceopticalflowimageformatsnv)
- [`PFN_vkGetPhysicalDevicePresentRectanglesKHR`](#pfn_vkgetphysicaldevicepresentrectangleskhr)
- [`PFN_vkGetPhysicalDeviceProperties2`](#pfn_vkgetphysicaldeviceproperties2)
- [`PFN_vkGetPhysicalDeviceQueueFamilyPerformanceQueryPassesKHR`](#pfn_vkgetphysicaldevicequeuefamilyperformancequerypasseskhr)
- [`PFN_vkGetPhysicalDeviceQueueFamilyProperties2`](#pfn_vkgetphysicaldevicequeuefamilyproperties2)
- [`PFN_vkGetPhysicalDeviceScreenPresentationSupportQNX`](#pfn_vkgetphysicaldevicescreenpresentationsupportqnx)
- [`PFN_vkGetPhysicalDeviceSparseImageFormatProperties2`](#pfn_vkgetphysicaldevicesparseimageformatproperties2)
- [`PFN_vkGetPhysicalDeviceSupportedFramebufferMixedSamplesCombinationsNV`](#pfn_vkgetphysicaldevicesupportedframebuffermixedsamplescombinationsnv)
- [`PFN_vkGetPhysicalDeviceSurfaceCapabilities2EXT`](#pfn_vkgetphysicaldevicesurfacecapabilities2ext)
- [`PFN_vkGetPhysicalDeviceSurfaceCapabilities2KHR`](#pfn_vkgetphysicaldevicesurfacecapabilities2khr)
- [`PFN_vkGetPhysicalDeviceSurfaceCapabilitiesKHR`](#pfn_vkgetphysicaldevicesurfacecapabilitieskhr)
- [`PFN_vkGetPhysicalDeviceSurfaceFormats2KHR`](#pfn_vkgetphysicaldevicesurfaceformats2khr)
- [`PFN_vkGetPhysicalDeviceSurfaceFormatsKHR`](#pfn_vkgetphysicaldevicesurfaceformatskhr)
- [`PFN_vkGetPhysicalDeviceSurfacePresentModes2EXT`](#pfn_vkgetphysicaldevicesurfacepresentmodes2ext)
- [`PFN_vkGetPhysicalDeviceSurfacePresentModesKHR`](#pfn_vkgetphysicaldevicesurfacepresentmodeskhr)
- [`PFN_vkGetPhysicalDeviceSurfaceSupportKHR`](#pfn_vkgetphysicaldevicesurfacesupportkhr)
- [`PFN_vkGetPhysicalDeviceToolProperties`](#pfn_vkgetphysicaldevicetoolproperties)
- [`PFN_vkGetPhysicalDeviceVideoCapabilitiesKHR`](#pfn_vkgetphysicaldevicevideocapabilitieskhr)
- [`PFN_vkGetPhysicalDeviceVideoEncodeQualityLevelPropertiesKHR`](#pfn_vkgetphysicaldevicevideoencodequalitylevelpropertieskhr)
- [`PFN_vkGetPhysicalDeviceVideoFormatPropertiesKHR`](#pfn_vkgetphysicaldevicevideoformatpropertieskhr)
- [`PFN_vkGetPhysicalDeviceWaylandPresentationSupportKHR`](#pfn_vkgetphysicaldevicewaylandpresentationsupportkhr)
- [`PFN_vkGetPhysicalDeviceWin32PresentationSupportKHR`](#pfn_vkgetphysicaldevicewin32presentationsupportkhr)
- [`PFN_vkGetPhysicalDeviceXcbPresentationSupportKHR`](#pfn_vkgetphysicaldevicexcbpresentationsupportkhr)
- [`PFN_vkGetPhysicalDeviceXlibPresentationSupportKHR`](#pfn_vkgetphysicaldevicexlibpresentationsupportkhr)
- [`PFN_vkGetPipelineExecutableInternalRepresentationsKHR`](#pfn_vkgetpipelineexecutableinternalrepresentationskhr)
- [`PFN_vkGetPipelineExecutablePropertiesKHR`](#pfn_vkgetpipelineexecutablepropertieskhr)
- [`PFN_vkGetPipelineExecutableStatisticsKHR`](#pfn_vkgetpipelineexecutablestatisticskhr)
- [`PFN_vkGetPipelineIndirectDeviceAddressNV`](#pfn_vkgetpipelineindirectdeviceaddressnv)
- [`PFN_vkGetPipelineIndirectMemoryRequirementsNV`](#pfn_vkgetpipelineindirectmemoryrequirementsnv)
- [`PFN_vkGetPipelinePropertiesEXT`](#pfn_vkgetpipelinepropertiesext)
- [`PFN_vkGetPrivateData`](#pfn_vkgetprivatedata)
- [`PFN_vkGetQueueCheckpointData2NV`](#pfn_vkgetqueuecheckpointdata2nv)
- [`PFN_vkGetQueueCheckpointDataNV`](#pfn_vkgetqueuecheckpointdatanv)
- [`PFN_vkGetRandROutputDisplayEXT`](#pfn_vkgetrandroutputdisplayext)
- [`PFN_vkGetRayTracingCaptureReplayShaderGroupHandlesKHR`](#pfn_vkgetraytracingcapturereplayshadergrouphandleskhr)
- [`PFN_vkGetRayTracingShaderGroupHandlesKHR`](#pfn_vkgetraytracingshadergrouphandleskhr)
- [`PFN_vkGetRayTracingShaderGroupStackSizeKHR`](#pfn_vkgetraytracingshadergroupstacksizekhr)
- [`PFN_vkGetRefreshCycleDurationGOOGLE`](#pfn_vkgetrefreshcycledurationgoogle)
- [`PFN_vkGetRenderingAreaGranularityKHR`](#pfn_vkgetrenderingareagranularitykhr)
- [`PFN_vkGetSamplerOpaqueCaptureDescriptorDataEXT`](#pfn_vkgetsampleropaquecapturedescriptordataext)
- [`PFN_vkGetScreenBufferPropertiesQNX`](#pfn_vkgetscreenbufferpropertiesqnx)
- [`PFN_vkGetSemaphoreCounterValue`](#pfn_vkgetsemaphorecountervalue)
- [`PFN_vkGetSemaphoreFdKHR`](#pfn_vkgetsemaphorefdkhr)
- [`PFN_vkGetSemaphoreWin32HandleKHR`](#pfn_vkgetsemaphorewin32handlekhr)
- [`PFN_vkGetSemaphoreZirconHandleFUCHSIA`](#pfn_vkgetsemaphorezirconhandlefuchsia)
- [`PFN_vkGetShaderBinaryDataEXT`](#pfn_vkgetshaderbinarydataext)
- [`PFN_vkGetShaderInfoAMD`](#pfn_vkgetshaderinfoamd)
- [`PFN_vkGetShaderModuleCreateInfoIdentifierEXT`](#pfn_vkgetshadermodulecreateinfoidentifierext)
- [`PFN_vkGetShaderModuleIdentifierEXT`](#pfn_vkgetshadermoduleidentifierext)
- [`PFN_vkGetSwapchainCounterEXT`](#pfn_vkgetswapchaincounterext)
- [`PFN_vkGetSwapchainGrallocUsage2ANDROID`](#pfn_vkgetswapchaingrallocusage2android)
- [`PFN_vkGetSwapchainGrallocUsageANDROID`](#pfn_vkgetswapchaingrallocusageandroid)
- [`PFN_vkGetSwapchainImagesKHR`](#pfn_vkgetswapchainimageskhr)
- [`PFN_vkGetSwapchainStatusKHR`](#pfn_vkgetswapchainstatuskhr)
- [`PFN_vkGetValidationCacheDataEXT`](#pfn_vkgetvalidationcachedataext)
- [`PFN_vkGetVideoSessionMemoryRequirementsKHR`](#pfn_vkgetvideosessionmemoryrequirementskhr)
- [`PFN_vkGetWinrtDisplayNV`](#pfn_vkgetwinrtdisplaynv)
- [`PFN_vkImportFenceFdKHR`](#pfn_vkimportfencefdkhr)
- [`PFN_vkImportFenceWin32HandleKHR`](#pfn_vkimportfencewin32handlekhr)
- [`PFN_vkImportSemaphoreFdKHR`](#pfn_vkimportsemaphorefdkhr)
- [`PFN_vkImportSemaphoreWin32HandleKHR`](#pfn_vkimportsemaphorewin32handlekhr)
- [`PFN_vkImportSemaphoreZirconHandleFUCHSIA`](#pfn_vkimportsemaphorezirconhandlefuchsia)
- [`PFN_vkInitializePerformanceApiINTEL`](#pfn_vkinitializeperformanceapiintel)
- [`PFN_vkLatencySleepNV`](#pfn_vklatencysleepnv)
- [`PFN_vkMapMemory2KHR`](#pfn_vkmapmemory2khr)
- [`PFN_vkMergeValidationCachesEXT`](#pfn_vkmergevalidationcachesext)
- [`PFN_vkQueueBeginDebugUtilsLabelEXT`](#pfn_vkqueuebegindebugutilslabelext)
- [`PFN_vkQueueEndDebugUtilsLabelEXT`](#pfn_vkqueueenddebugutilslabelext)
- [`PFN_vkQueueInsertDebugUtilsLabelEXT`](#pfn_vkqueueinsertdebugutilslabelext)
- [`PFN_vkQueueNotifyOutOfBandNV`](#pfn_vkqueuenotifyoutofbandnv)
- [`PFN_vkQueuePresentKHR`](#pfn_vkqueuepresentkhr)
- [`PFN_vkQueueSetPerformanceConfigurationINTEL`](#pfn_vkqueuesetperformanceconfigurationintel)
- [`PFN_vkQueueSignalReleaseImageANDROID`](#pfn_vkqueuesignalreleaseimageandroid)
- [`PFN_vkQueueSubmit2`](#pfn_vkqueuesubmit2)
- [`PFN_vkRegisterDeviceEventEXT`](#pfn_vkregisterdeviceeventext)
- [`PFN_vkRegisterDisplayEventEXT`](#pfn_vkregisterdisplayeventext)
- [`PFN_vkReleaseDisplayEXT`](#pfn_vkreleasedisplayext)
- [`PFN_vkReleaseFullScreenExclusiveModeEXT`](#pfn_vkreleasefullscreenexclusivemodeext)
- [`PFN_vkReleasePerformanceConfigurationINTEL`](#pfn_vkreleaseperformanceconfigurationintel)
- [`PFN_vkReleaseProfilingLockKHR`](#pfn_vkreleaseprofilinglockkhr)
- [`PFN_vkReleaseSwapchainImagesEXT`](#pfn_vkreleaseswapchainimagesext)
- [`PFN_vkResetQueryPool`](#pfn_vkresetquerypool)
- [`PFN_vkSetBufferCollectionBufferConstraintsFUCHSIA`](#pfn_vksetbuffercollectionbufferconstraintsfuchsia)
- [`PFN_vkSetBufferCollectionImageConstraintsFUCHSIA`](#pfn_vksetbuffercollectionimageconstraintsfuchsia)
- [`PFN_vkSetDebugUtilsObjectNameEXT`](#pfn_vksetdebugutilsobjectnameext)
- [`PFN_vkSetDebugUtilsObjectTagEXT`](#pfn_vksetdebugutilsobjecttagext)
- [`PFN_vkSetDeviceMemoryPriorityEXT`](#pfn_vksetdevicememorypriorityext)
- [`PFN_vkSetHdrMetadataEXT`](#pfn_vksethdrmetadataext)
- [`PFN_vkSetLatencyMarkerNV`](#pfn_vksetlatencymarkernv)
- [`PFN_vkSetLatencySleepModeNV`](#pfn_vksetlatencysleepmodenv)
- [`PFN_vkSetLocalDimmingAMD`](#pfn_vksetlocaldimmingamd)
- [`PFN_vkSetPrivateData`](#pfn_vksetprivatedata)
- [`PFN_vkSignalSemaphore`](#pfn_vksignalsemaphore)
- [`PFN_vkSubmitDebugUtilsMessageEXT`](#pfn_vksubmitdebugutilsmessageext)
- [`PFN_vkTransitionImageLayoutEXT`](#pfn_vktransitionimagelayoutext)
- [`PFN_vkTrimCommandPool`](#pfn_vktrimcommandpool)
- [`PFN_vkUninitializePerformanceApiINTEL`](#pfn_vkuninitializeperformanceapiintel)
- [`PFN_vkUnmapMemory2KHR`](#pfn_vkunmapmemory2khr)
- [`PFN_vkUpdateDescriptorSetWithTemplate`](#pfn_vkupdatedescriptorsetwithtemplate)
- [`PFN_vkUpdateVideoSessionParametersKHR`](#pfn_vkupdatevideosessionparameterskhr)
- [`PFN_vkWaitForPresentKHR`](#pfn_vkwaitforpresentkhr)
- [`PFN_vkWaitSemaphores`](#pfn_vkwaitsemaphores)
- [`PFN_vkWriteAccelerationStructuresPropertiesKHR`](#pfn_vkwriteaccelerationstructurespropertieskhr)
- [`PFN_vkWriteMicromapsPropertiesEXT`](#pfn_vkwritemicromapspropertiesext)

---

## ash::vk::extensions::AMDX_SHADER_ENQUEUE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::AMDX_SHADER_ENQUEUE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::AMD_BUFFER_MARKER_NAME

*Constant*: `&CStr`



## ash::vk::extensions::AMD_BUFFER_MARKER_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::AMD_DEVICE_COHERENT_MEMORY_NAME

*Constant*: `&CStr`



## ash::vk::extensions::AMD_DEVICE_COHERENT_MEMORY_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::AMD_DISPLAY_NATIVE_HDR_NAME

*Constant*: `&CStr`



## ash::vk::extensions::AMD_DISPLAY_NATIVE_HDR_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::AMD_DRAW_INDIRECT_COUNT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::AMD_DRAW_INDIRECT_COUNT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::AMD_GCN_SHADER_NAME

*Constant*: `&CStr`



## ash::vk::extensions::AMD_GCN_SHADER_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::AMD_GPU_SHADER_HALF_FLOAT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::AMD_GPU_SHADER_HALF_FLOAT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::AMD_GPU_SHADER_INT16_NAME

*Constant*: `&CStr`



## ash::vk::extensions::AMD_GPU_SHADER_INT16_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::AMD_MEMORY_OVERALLOCATION_BEHAVIOR_NAME

*Constant*: `&CStr`



## ash::vk::extensions::AMD_MEMORY_OVERALLOCATION_BEHAVIOR_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::AMD_MIXED_ATTACHMENT_SAMPLES_NAME

*Constant*: `&CStr`



## ash::vk::extensions::AMD_MIXED_ATTACHMENT_SAMPLES_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::AMD_NEGATIVE_VIEWPORT_HEIGHT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::AMD_NEGATIVE_VIEWPORT_HEIGHT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::AMD_PIPELINE_COMPILER_CONTROL_NAME

*Constant*: `&CStr`



## ash::vk::extensions::AMD_PIPELINE_COMPILER_CONTROL_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::AMD_RASTERIZATION_ORDER_NAME

*Constant*: `&CStr`



## ash::vk::extensions::AMD_RASTERIZATION_ORDER_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::AMD_SHADER_BALLOT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::AMD_SHADER_BALLOT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::AMD_SHADER_CORE_PROPERTIES2_NAME

*Constant*: `&CStr`



## ash::vk::extensions::AMD_SHADER_CORE_PROPERTIES2_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::AMD_SHADER_CORE_PROPERTIES_NAME

*Constant*: `&CStr`



## ash::vk::extensions::AMD_SHADER_CORE_PROPERTIES_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::AMD_SHADER_EARLY_AND_LATE_FRAGMENT_TESTS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::AMD_SHADER_EARLY_AND_LATE_FRAGMENT_TESTS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::AMD_SHADER_EXPLICIT_VERTEX_PARAMETER_NAME

*Constant*: `&CStr`



## ash::vk::extensions::AMD_SHADER_EXPLICIT_VERTEX_PARAMETER_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::AMD_SHADER_FRAGMENT_MASK_NAME

*Constant*: `&CStr`



## ash::vk::extensions::AMD_SHADER_FRAGMENT_MASK_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::AMD_SHADER_IMAGE_LOAD_STORE_LOD_NAME

*Constant*: `&CStr`



## ash::vk::extensions::AMD_SHADER_IMAGE_LOAD_STORE_LOD_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::AMD_SHADER_INFO_NAME

*Constant*: `&CStr`



## ash::vk::extensions::AMD_SHADER_INFO_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::AMD_SHADER_TRINARY_MINMAX_NAME

*Constant*: `&CStr`



## ash::vk::extensions::AMD_SHADER_TRINARY_MINMAX_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::AMD_TEXTURE_GATHER_BIAS_LOD_NAME

*Constant*: `&CStr`



## ash::vk::extensions::AMD_TEXTURE_GATHER_BIAS_LOD_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::ANDROID_EXTERNAL_FORMAT_RESOLVE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::ANDROID_EXTERNAL_FORMAT_RESOLVE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::ANDROID_EXTERNAL_MEMORY_ANDROID_HARDWARE_BUFFER_NAME

*Constant*: `&CStr`



## ash::vk::extensions::ANDROID_EXTERNAL_MEMORY_ANDROID_HARDWARE_BUFFER_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::ANDROID_NATIVE_BUFFER_NAME

*Constant*: `&CStr`



## ash::vk::extensions::ANDROID_NATIVE_BUFFER_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::ARM_RASTERIZATION_ORDER_ATTACHMENT_ACCESS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::ARM_RASTERIZATION_ORDER_ATTACHMENT_ACCESS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::ARM_RENDER_PASS_STRIPED_NAME

*Constant*: `&CStr`



## ash::vk::extensions::ARM_RENDER_PASS_STRIPED_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::ARM_SCHEDULING_CONTROLS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::ARM_SCHEDULING_CONTROLS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::ARM_SHADER_CORE_BUILTINS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::ARM_SHADER_CORE_BUILTINS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::ARM_SHADER_CORE_PROPERTIES_NAME

*Constant*: `&CStr`



## ash::vk::extensions::ARM_SHADER_CORE_PROPERTIES_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_4444_FORMATS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_4444_FORMATS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_ACQUIRE_DRM_DISPLAY_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_ACQUIRE_DRM_DISPLAY_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_ACQUIRE_XLIB_DISPLAY_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_ACQUIRE_XLIB_DISPLAY_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_ASTC_DECODE_MODE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_ASTC_DECODE_MODE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_ATTACHMENT_FEEDBACK_LOOP_DYNAMIC_STATE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_ATTACHMENT_FEEDBACK_LOOP_DYNAMIC_STATE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_ATTACHMENT_FEEDBACK_LOOP_LAYOUT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_ATTACHMENT_FEEDBACK_LOOP_LAYOUT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_BLEND_OPERATION_ADVANCED_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_BLEND_OPERATION_ADVANCED_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_BORDER_COLOR_SWIZZLE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_BORDER_COLOR_SWIZZLE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_BUFFER_DEVICE_ADDRESS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_BUFFER_DEVICE_ADDRESS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_CALIBRATED_TIMESTAMPS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_CALIBRATED_TIMESTAMPS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_COLOR_WRITE_ENABLE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_COLOR_WRITE_ENABLE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_CONDITIONAL_RENDERING_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_CONDITIONAL_RENDERING_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_CONSERVATIVE_RASTERIZATION_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_CONSERVATIVE_RASTERIZATION_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_CUSTOM_BORDER_COLOR_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_CUSTOM_BORDER_COLOR_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_DEBUG_MARKER_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_DEBUG_MARKER_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_DEBUG_REPORT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_DEBUG_REPORT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_DEBUG_UTILS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_DEBUG_UTILS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_DEPTH_BIAS_CONTROL_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_DEPTH_BIAS_CONTROL_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_DEPTH_CLAMP_ZERO_ONE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_DEPTH_CLAMP_ZERO_ONE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_DEPTH_CLIP_CONTROL_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_DEPTH_CLIP_CONTROL_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_DEPTH_CLIP_ENABLE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_DEPTH_CLIP_ENABLE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_DEPTH_RANGE_UNRESTRICTED_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_DEPTH_RANGE_UNRESTRICTED_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_DESCRIPTOR_BUFFER_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_DESCRIPTOR_BUFFER_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_DESCRIPTOR_INDEXING_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_DESCRIPTOR_INDEXING_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_DEVICE_ADDRESS_BINDING_REPORT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_DEVICE_ADDRESS_BINDING_REPORT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_DEVICE_FAULT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_DEVICE_FAULT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_DEVICE_MEMORY_REPORT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_DEVICE_MEMORY_REPORT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_DIRECTFB_SURFACE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_DIRECTFB_SURFACE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_DIRECT_MODE_DISPLAY_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_DIRECT_MODE_DISPLAY_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_DISCARD_RECTANGLES_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_DISCARD_RECTANGLES_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_DISPLAY_CONTROL_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_DISPLAY_CONTROL_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_DISPLAY_SURFACE_COUNTER_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_DISPLAY_SURFACE_COUNTER_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_DYNAMIC_RENDERING_UNUSED_ATTACHMENTS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_DYNAMIC_RENDERING_UNUSED_ATTACHMENTS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_EXTENDED_DYNAMIC_STATE2_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_EXTENDED_DYNAMIC_STATE2_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_EXTENDED_DYNAMIC_STATE3_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_EXTENDED_DYNAMIC_STATE3_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_EXTENDED_DYNAMIC_STATE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_EXTENDED_DYNAMIC_STATE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_EXTERNAL_MEMORY_ACQUIRE_UNMODIFIED_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_EXTERNAL_MEMORY_ACQUIRE_UNMODIFIED_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_EXTERNAL_MEMORY_DMA_BUF_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_EXTERNAL_MEMORY_DMA_BUF_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_EXTERNAL_MEMORY_HOST_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_EXTERNAL_MEMORY_HOST_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_FILTER_CUBIC_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_FILTER_CUBIC_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_FRAGMENT_DENSITY_MAP2_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_FRAGMENT_DENSITY_MAP2_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_FRAGMENT_DENSITY_MAP_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_FRAGMENT_DENSITY_MAP_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_FRAGMENT_SHADER_INTERLOCK_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_FRAGMENT_SHADER_INTERLOCK_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_FRAME_BOUNDARY_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_FRAME_BOUNDARY_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_FULL_SCREEN_EXCLUSIVE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_FULL_SCREEN_EXCLUSIVE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_GLOBAL_PRIORITY_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_GLOBAL_PRIORITY_QUERY_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_GLOBAL_PRIORITY_QUERY_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_GLOBAL_PRIORITY_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_GRAPHICS_PIPELINE_LIBRARY_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_GRAPHICS_PIPELINE_LIBRARY_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_HDR_METADATA_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_HDR_METADATA_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_HEADLESS_SURFACE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_HEADLESS_SURFACE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_HOST_IMAGE_COPY_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_HOST_IMAGE_COPY_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_HOST_QUERY_RESET_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_HOST_QUERY_RESET_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_IMAGE_2D_VIEW_OF_3D_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_IMAGE_2D_VIEW_OF_3D_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_IMAGE_COMPRESSION_CONTROL_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_IMAGE_COMPRESSION_CONTROL_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_IMAGE_COMPRESSION_CONTROL_SWAPCHAIN_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_IMAGE_COMPRESSION_CONTROL_SWAPCHAIN_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_IMAGE_DRM_FORMAT_MODIFIER_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_IMAGE_DRM_FORMAT_MODIFIER_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_IMAGE_ROBUSTNESS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_IMAGE_ROBUSTNESS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_IMAGE_SLICED_VIEW_OF_3D_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_IMAGE_SLICED_VIEW_OF_3D_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_IMAGE_VIEW_MIN_LOD_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_IMAGE_VIEW_MIN_LOD_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_INDEX_TYPE_UINT8_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_INDEX_TYPE_UINT8_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_INLINE_UNIFORM_BLOCK_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_INLINE_UNIFORM_BLOCK_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_LAYER_SETTINGS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_LAYER_SETTINGS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_LEGACY_DITHERING_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_LEGACY_DITHERING_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_LINE_RASTERIZATION_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_LINE_RASTERIZATION_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_LOAD_STORE_OP_NONE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_LOAD_STORE_OP_NONE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_MAP_MEMORY_PLACED_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_MAP_MEMORY_PLACED_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_MEMORY_BUDGET_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_MEMORY_BUDGET_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_MEMORY_PRIORITY_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_MEMORY_PRIORITY_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_MESH_SHADER_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_MESH_SHADER_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_METAL_OBJECTS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_METAL_OBJECTS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_METAL_SURFACE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_METAL_SURFACE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_MULTISAMPLED_RENDER_TO_SINGLE_SAMPLED_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_MULTISAMPLED_RENDER_TO_SINGLE_SAMPLED_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_MULTI_DRAW_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_MULTI_DRAW_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_MUTABLE_DESCRIPTOR_TYPE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_MUTABLE_DESCRIPTOR_TYPE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_NESTED_COMMAND_BUFFER_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_NESTED_COMMAND_BUFFER_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_NON_SEAMLESS_CUBE_MAP_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_NON_SEAMLESS_CUBE_MAP_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_OPACITY_MICROMAP_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_OPACITY_MICROMAP_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_PAGEABLE_DEVICE_LOCAL_MEMORY_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_PAGEABLE_DEVICE_LOCAL_MEMORY_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_PCI_BUS_INFO_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_PCI_BUS_INFO_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_PHYSICAL_DEVICE_DRM_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_PHYSICAL_DEVICE_DRM_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_PIPELINE_CREATION_CACHE_CONTROL_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_PIPELINE_CREATION_CACHE_CONTROL_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_PIPELINE_CREATION_FEEDBACK_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_PIPELINE_CREATION_FEEDBACK_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_PIPELINE_LIBRARY_GROUP_HANDLES_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_PIPELINE_LIBRARY_GROUP_HANDLES_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_PIPELINE_PROPERTIES_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_PIPELINE_PROPERTIES_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_PIPELINE_PROTECTED_ACCESS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_PIPELINE_PROTECTED_ACCESS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_PIPELINE_ROBUSTNESS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_PIPELINE_ROBUSTNESS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_POST_DEPTH_COVERAGE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_POST_DEPTH_COVERAGE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_PRIMITIVES_GENERATED_QUERY_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_PRIMITIVES_GENERATED_QUERY_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_PRIMITIVE_TOPOLOGY_LIST_RESTART_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_PRIMITIVE_TOPOLOGY_LIST_RESTART_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_PRIVATE_DATA_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_PRIVATE_DATA_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_PROVOKING_VERTEX_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_PROVOKING_VERTEX_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_QUEUE_FAMILY_FOREIGN_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_QUEUE_FAMILY_FOREIGN_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_RASTERIZATION_ORDER_ATTACHMENT_ACCESS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_RASTERIZATION_ORDER_ATTACHMENT_ACCESS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_RGBA10X6_FORMATS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_RGBA10X6_FORMATS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_ROBUSTNESS2_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_ROBUSTNESS2_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_SAMPLER_FILTER_MINMAX_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_SAMPLER_FILTER_MINMAX_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_SAMPLE_LOCATIONS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_SAMPLE_LOCATIONS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_SCALAR_BLOCK_LAYOUT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_SCALAR_BLOCK_LAYOUT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_SEPARATE_STENCIL_USAGE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_SEPARATE_STENCIL_USAGE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_SHADER_ATOMIC_FLOAT2_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_SHADER_ATOMIC_FLOAT2_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_SHADER_ATOMIC_FLOAT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_SHADER_ATOMIC_FLOAT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_SHADER_DEMOTE_TO_HELPER_INVOCATION_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_SHADER_DEMOTE_TO_HELPER_INVOCATION_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_SHADER_IMAGE_ATOMIC_INT64_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_SHADER_IMAGE_ATOMIC_INT64_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_SHADER_MODULE_IDENTIFIER_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_SHADER_MODULE_IDENTIFIER_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_SHADER_OBJECT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_SHADER_OBJECT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_SHADER_STENCIL_EXPORT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_SHADER_STENCIL_EXPORT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_SHADER_SUBGROUP_BALLOT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_SHADER_SUBGROUP_BALLOT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_SHADER_SUBGROUP_VOTE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_SHADER_SUBGROUP_VOTE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_SHADER_TILE_IMAGE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_SHADER_TILE_IMAGE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_SHADER_VIEWPORT_INDEX_LAYER_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_SHADER_VIEWPORT_INDEX_LAYER_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_SUBGROUP_SIZE_CONTROL_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_SUBGROUP_SIZE_CONTROL_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_SUBPASS_MERGE_FEEDBACK_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_SUBPASS_MERGE_FEEDBACK_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_SURFACE_MAINTENANCE1_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_SURFACE_MAINTENANCE1_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_SWAPCHAIN_COLORSPACE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_SWAPCHAIN_COLORSPACE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_SWAPCHAIN_MAINTENANCE1_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_SWAPCHAIN_MAINTENANCE1_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_TEXEL_BUFFER_ALIGNMENT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_TEXEL_BUFFER_ALIGNMENT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_TEXTURE_COMPRESSION_ASTC_HDR_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_TEXTURE_COMPRESSION_ASTC_HDR_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_TOOLING_INFO_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_TOOLING_INFO_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_TRANSFORM_FEEDBACK_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_TRANSFORM_FEEDBACK_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_VALIDATION_CACHE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_VALIDATION_CACHE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_VALIDATION_FEATURES_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_VALIDATION_FEATURES_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_VALIDATION_FLAGS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_VALIDATION_FLAGS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_VERTEX_ATTRIBUTE_DIVISOR_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_VERTEX_ATTRIBUTE_DIVISOR_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_VERTEX_INPUT_DYNAMIC_STATE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_VERTEX_INPUT_DYNAMIC_STATE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_YCBCR_2PLANE_444_FORMATS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_YCBCR_2PLANE_444_FORMATS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::EXT_YCBCR_IMAGE_ARRAYS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::EXT_YCBCR_IMAGE_ARRAYS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::FUCHSIA_BUFFER_COLLECTION_NAME

*Constant*: `&CStr`



## ash::vk::extensions::FUCHSIA_BUFFER_COLLECTION_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::FUCHSIA_EXTERNAL_MEMORY_NAME

*Constant*: `&CStr`



## ash::vk::extensions::FUCHSIA_EXTERNAL_MEMORY_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::FUCHSIA_EXTERNAL_SEMAPHORE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::FUCHSIA_EXTERNAL_SEMAPHORE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::FUCHSIA_IMAGEPIPE_SURFACE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::FUCHSIA_IMAGEPIPE_SURFACE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::GGP_FRAME_TOKEN_NAME

*Constant*: `&CStr`



## ash::vk::extensions::GGP_FRAME_TOKEN_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::GGP_STREAM_DESCRIPTOR_SURFACE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::GGP_STREAM_DESCRIPTOR_SURFACE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::GOOGLE_DECORATE_STRING_NAME

*Constant*: `&CStr`



## ash::vk::extensions::GOOGLE_DECORATE_STRING_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::GOOGLE_DISPLAY_TIMING_NAME

*Constant*: `&CStr`



## ash::vk::extensions::GOOGLE_DISPLAY_TIMING_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::GOOGLE_HLSL_FUNCTIONALITY1_NAME

*Constant*: `&CStr`



## ash::vk::extensions::GOOGLE_HLSL_FUNCTIONALITY1_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::GOOGLE_SURFACELESS_QUERY_NAME

*Constant*: `&CStr`



## ash::vk::extensions::GOOGLE_SURFACELESS_QUERY_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::GOOGLE_USER_TYPE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::GOOGLE_USER_TYPE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::HUAWEI_CLUSTER_CULLING_SHADER_NAME

*Constant*: `&CStr`



## ash::vk::extensions::HUAWEI_CLUSTER_CULLING_SHADER_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::HUAWEI_INVOCATION_MASK_NAME

*Constant*: `&CStr`



## ash::vk::extensions::HUAWEI_INVOCATION_MASK_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::HUAWEI_SUBPASS_SHADING_NAME

*Constant*: `&CStr`



## ash::vk::extensions::HUAWEI_SUBPASS_SHADING_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::IMG_FILTER_CUBIC_NAME

*Constant*: `&CStr`



## ash::vk::extensions::IMG_FILTER_CUBIC_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::IMG_FORMAT_PVRTC_NAME

*Constant*: `&CStr`



## ash::vk::extensions::IMG_FORMAT_PVRTC_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::IMG_RELAXED_LINE_RASTERIZATION_NAME

*Constant*: `&CStr`



## ash::vk::extensions::IMG_RELAXED_LINE_RASTERIZATION_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::INTEL_PERFORMANCE_QUERY_NAME

*Constant*: `&CStr`



## ash::vk::extensions::INTEL_PERFORMANCE_QUERY_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::INTEL_SHADER_INTEGER_FUNCTIONS2_NAME

*Constant*: `&CStr`



## ash::vk::extensions::INTEL_SHADER_INTEGER_FUNCTIONS2_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_16BIT_STORAGE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_16BIT_STORAGE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_8BIT_STORAGE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_8BIT_STORAGE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_ACCELERATION_STRUCTURE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_ACCELERATION_STRUCTURE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_ANDROID_SURFACE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_ANDROID_SURFACE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_BIND_MEMORY2_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_BIND_MEMORY2_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_BUFFER_DEVICE_ADDRESS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_BUFFER_DEVICE_ADDRESS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_CALIBRATED_TIMESTAMPS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_CALIBRATED_TIMESTAMPS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_COOPERATIVE_MATRIX_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_COOPERATIVE_MATRIX_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_COPY_COMMANDS2_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_COPY_COMMANDS2_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_CREATE_RENDERPASS2_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_CREATE_RENDERPASS2_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_DEDICATED_ALLOCATION_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_DEDICATED_ALLOCATION_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_DEFERRED_HOST_OPERATIONS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_DEFERRED_HOST_OPERATIONS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_DEPTH_STENCIL_RESOLVE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_DEPTH_STENCIL_RESOLVE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_DESCRIPTOR_UPDATE_TEMPLATE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_DESCRIPTOR_UPDATE_TEMPLATE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_DEVICE_GROUP_CREATION_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_DEVICE_GROUP_CREATION_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_DEVICE_GROUP_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_DEVICE_GROUP_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_DISPLAY_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_DISPLAY_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_DISPLAY_SWAPCHAIN_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_DISPLAY_SWAPCHAIN_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_DRAW_INDIRECT_COUNT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_DRAW_INDIRECT_COUNT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_DRIVER_PROPERTIES_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_DRIVER_PROPERTIES_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_DYNAMIC_RENDERING_LOCAL_READ_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_DYNAMIC_RENDERING_LOCAL_READ_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_DYNAMIC_RENDERING_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_DYNAMIC_RENDERING_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_EXTERNAL_FENCE_CAPABILITIES_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_EXTERNAL_FENCE_CAPABILITIES_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_EXTERNAL_FENCE_FD_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_EXTERNAL_FENCE_FD_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_EXTERNAL_FENCE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_EXTERNAL_FENCE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_EXTERNAL_FENCE_WIN32_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_EXTERNAL_FENCE_WIN32_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_EXTERNAL_MEMORY_CAPABILITIES_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_EXTERNAL_MEMORY_CAPABILITIES_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_EXTERNAL_MEMORY_FD_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_EXTERNAL_MEMORY_FD_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_EXTERNAL_MEMORY_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_EXTERNAL_MEMORY_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_EXTERNAL_MEMORY_WIN32_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_EXTERNAL_MEMORY_WIN32_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_EXTERNAL_SEMAPHORE_CAPABILITIES_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_EXTERNAL_SEMAPHORE_CAPABILITIES_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_EXTERNAL_SEMAPHORE_FD_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_EXTERNAL_SEMAPHORE_FD_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_EXTERNAL_SEMAPHORE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_EXTERNAL_SEMAPHORE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_EXTERNAL_SEMAPHORE_WIN32_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_EXTERNAL_SEMAPHORE_WIN32_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_FORMAT_FEATURE_FLAGS2_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_FORMAT_FEATURE_FLAGS2_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_FRAGMENT_SHADER_BARYCENTRIC_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_FRAGMENT_SHADER_BARYCENTRIC_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_FRAGMENT_SHADING_RATE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_FRAGMENT_SHADING_RATE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_GET_DISPLAY_PROPERTIES2_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_GET_DISPLAY_PROPERTIES2_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_GET_MEMORY_REQUIREMENTS2_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_GET_MEMORY_REQUIREMENTS2_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_GET_PHYSICAL_DEVICE_PROPERTIES2_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_GET_PHYSICAL_DEVICE_PROPERTIES2_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_GET_SURFACE_CAPABILITIES2_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_GET_SURFACE_CAPABILITIES2_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_GLOBAL_PRIORITY_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_GLOBAL_PRIORITY_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_IMAGELESS_FRAMEBUFFER_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_IMAGELESS_FRAMEBUFFER_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_IMAGE_FORMAT_LIST_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_IMAGE_FORMAT_LIST_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_INCREMENTAL_PRESENT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_INCREMENTAL_PRESENT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_INDEX_TYPE_UINT8_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_INDEX_TYPE_UINT8_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_LINE_RASTERIZATION_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_LINE_RASTERIZATION_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_LOAD_STORE_OP_NONE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_LOAD_STORE_OP_NONE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_MAINTENANCE1_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_MAINTENANCE1_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_MAINTENANCE2_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_MAINTENANCE2_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_MAINTENANCE3_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_MAINTENANCE3_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_MAINTENANCE4_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_MAINTENANCE4_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_MAINTENANCE5_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_MAINTENANCE5_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_MAINTENANCE6_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_MAINTENANCE6_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_MAP_MEMORY2_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_MAP_MEMORY2_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_MULTIVIEW_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_MULTIVIEW_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_PERFORMANCE_QUERY_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_PERFORMANCE_QUERY_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_PIPELINE_EXECUTABLE_PROPERTIES_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_PIPELINE_EXECUTABLE_PROPERTIES_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_PIPELINE_LIBRARY_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_PIPELINE_LIBRARY_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_PORTABILITY_ENUMERATION_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_PORTABILITY_ENUMERATION_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_PORTABILITY_SUBSET_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_PORTABILITY_SUBSET_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_PRESENT_ID_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_PRESENT_ID_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_PRESENT_WAIT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_PRESENT_WAIT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_PUSH_DESCRIPTOR_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_PUSH_DESCRIPTOR_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_RAY_QUERY_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_RAY_QUERY_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_RAY_TRACING_MAINTENANCE1_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_RAY_TRACING_MAINTENANCE1_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_RAY_TRACING_PIPELINE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_RAY_TRACING_PIPELINE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_RAY_TRACING_POSITION_FETCH_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_RAY_TRACING_POSITION_FETCH_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_RELAXED_BLOCK_LAYOUT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_RELAXED_BLOCK_LAYOUT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_SAMPLER_MIRROR_CLAMP_TO_EDGE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_SAMPLER_MIRROR_CLAMP_TO_EDGE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_SAMPLER_YCBCR_CONVERSION_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_SAMPLER_YCBCR_CONVERSION_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_SEPARATE_DEPTH_STENCIL_LAYOUTS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_SEPARATE_DEPTH_STENCIL_LAYOUTS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_SHADER_ATOMIC_INT64_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_SHADER_ATOMIC_INT64_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_SHADER_CLOCK_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_SHADER_CLOCK_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_SHADER_DRAW_PARAMETERS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_SHADER_DRAW_PARAMETERS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_SHADER_EXPECT_ASSUME_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_SHADER_EXPECT_ASSUME_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_SHADER_FLOAT16_INT8_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_SHADER_FLOAT16_INT8_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_SHADER_FLOAT_CONTROLS2_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_SHADER_FLOAT_CONTROLS2_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_SHADER_FLOAT_CONTROLS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_SHADER_FLOAT_CONTROLS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_SHADER_INTEGER_DOT_PRODUCT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_SHADER_INTEGER_DOT_PRODUCT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_SHADER_MAXIMAL_RECONVERGENCE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_SHADER_MAXIMAL_RECONVERGENCE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_SHADER_NON_SEMANTIC_INFO_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_SHADER_NON_SEMANTIC_INFO_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_SHADER_QUAD_CONTROL_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_SHADER_QUAD_CONTROL_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_SHADER_SUBGROUP_EXTENDED_TYPES_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_SHADER_SUBGROUP_EXTENDED_TYPES_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_SHADER_SUBGROUP_ROTATE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_SHADER_SUBGROUP_ROTATE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_SHADER_SUBGROUP_UNIFORM_CONTROL_FLOW_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_SHADER_SUBGROUP_UNIFORM_CONTROL_FLOW_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_SHADER_TERMINATE_INVOCATION_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_SHADER_TERMINATE_INVOCATION_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_SHARED_PRESENTABLE_IMAGE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_SHARED_PRESENTABLE_IMAGE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_SPIRV_1_4_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_SPIRV_1_4_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_STORAGE_BUFFER_STORAGE_CLASS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_STORAGE_BUFFER_STORAGE_CLASS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_SURFACE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_SURFACE_PROTECTED_CAPABILITIES_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_SURFACE_PROTECTED_CAPABILITIES_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_SURFACE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_SWAPCHAIN_MUTABLE_FORMAT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_SWAPCHAIN_MUTABLE_FORMAT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_SWAPCHAIN_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_SWAPCHAIN_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_SYNCHRONIZATION2_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_SYNCHRONIZATION2_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_TIMELINE_SEMAPHORE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_TIMELINE_SEMAPHORE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_UNIFORM_BUFFER_STANDARD_LAYOUT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_UNIFORM_BUFFER_STANDARD_LAYOUT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_VARIABLE_POINTERS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_VARIABLE_POINTERS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_VERTEX_ATTRIBUTE_DIVISOR_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_VERTEX_ATTRIBUTE_DIVISOR_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_VIDEO_DECODE_AV1_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_VIDEO_DECODE_AV1_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_VIDEO_DECODE_H264_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_VIDEO_DECODE_H264_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_VIDEO_DECODE_H265_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_VIDEO_DECODE_H265_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_VIDEO_DECODE_QUEUE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_VIDEO_DECODE_QUEUE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_VIDEO_ENCODE_H264_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_VIDEO_ENCODE_H264_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_VIDEO_ENCODE_H265_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_VIDEO_ENCODE_H265_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_VIDEO_ENCODE_QUEUE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_VIDEO_ENCODE_QUEUE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_VIDEO_MAINTENANCE1_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_VIDEO_MAINTENANCE1_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_VIDEO_QUEUE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_VIDEO_QUEUE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_VULKAN_MEMORY_MODEL_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_VULKAN_MEMORY_MODEL_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_WAYLAND_SURFACE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_WAYLAND_SURFACE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_WIN32_KEYED_MUTEX_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_WIN32_KEYED_MUTEX_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_WIN32_SURFACE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_WIN32_SURFACE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_WORKGROUP_MEMORY_EXPLICIT_LAYOUT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_WORKGROUP_MEMORY_EXPLICIT_LAYOUT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_XCB_SURFACE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_XCB_SURFACE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_XLIB_SURFACE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_XLIB_SURFACE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::KHR_ZERO_INITIALIZE_WORKGROUP_MEMORY_NAME

*Constant*: `&CStr`



## ash::vk::extensions::KHR_ZERO_INITIALIZE_WORKGROUP_MEMORY_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::LUNARG_DIRECT_DRIVER_LOADING_NAME

*Constant*: `&CStr`



## ash::vk::extensions::LUNARG_DIRECT_DRIVER_LOADING_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::MSFT_LAYERED_DRIVER_NAME

*Constant*: `&CStr`



## ash::vk::extensions::MSFT_LAYERED_DRIVER_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::MVK_IOS_SURFACE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::MVK_IOS_SURFACE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::MVK_MACOS_SURFACE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::MVK_MACOS_SURFACE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NN_VI_SURFACE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NN_VI_SURFACE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NVX_BINARY_IMPORT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NVX_BINARY_IMPORT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NVX_IMAGE_VIEW_HANDLE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NVX_IMAGE_VIEW_HANDLE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NVX_MULTIVIEW_PER_VIEW_ATTRIBUTES_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NVX_MULTIVIEW_PER_VIEW_ATTRIBUTES_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_ACQUIRE_WINRT_DISPLAY_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_ACQUIRE_WINRT_DISPLAY_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_CLIP_SPACE_W_SCALING_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_CLIP_SPACE_W_SCALING_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_COMPUTE_SHADER_DERIVATIVES_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_COMPUTE_SHADER_DERIVATIVES_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_COOPERATIVE_MATRIX_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_COOPERATIVE_MATRIX_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_COPY_MEMORY_INDIRECT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_COPY_MEMORY_INDIRECT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_CORNER_SAMPLED_IMAGE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_CORNER_SAMPLED_IMAGE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_COVERAGE_REDUCTION_MODE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_COVERAGE_REDUCTION_MODE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_CUDA_KERNEL_LAUNCH_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_CUDA_KERNEL_LAUNCH_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_DEDICATED_ALLOCATION_IMAGE_ALIASING_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_DEDICATED_ALLOCATION_IMAGE_ALIASING_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_DEDICATED_ALLOCATION_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_DEDICATED_ALLOCATION_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_DESCRIPTOR_POOL_OVERALLOCATION_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_DESCRIPTOR_POOL_OVERALLOCATION_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_DEVICE_DIAGNOSTICS_CONFIG_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_DEVICE_DIAGNOSTICS_CONFIG_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_DEVICE_DIAGNOSTIC_CHECKPOINTS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_DEVICE_DIAGNOSTIC_CHECKPOINTS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_DEVICE_GENERATED_COMMANDS_COMPUTE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_DEVICE_GENERATED_COMMANDS_COMPUTE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_DEVICE_GENERATED_COMMANDS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_DEVICE_GENERATED_COMMANDS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_DISPLACEMENT_MICROMAP_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_DISPLACEMENT_MICROMAP_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_EXTENDED_SPARSE_ADDRESS_SPACE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_EXTENDED_SPARSE_ADDRESS_SPACE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_EXTERNAL_MEMORY_CAPABILITIES_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_EXTERNAL_MEMORY_CAPABILITIES_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_EXTERNAL_MEMORY_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_EXTERNAL_MEMORY_RDMA_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_EXTERNAL_MEMORY_RDMA_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_EXTERNAL_MEMORY_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_EXTERNAL_MEMORY_WIN32_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_EXTERNAL_MEMORY_WIN32_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_FILL_RECTANGLE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_FILL_RECTANGLE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_FRAGMENT_COVERAGE_TO_COLOR_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_FRAGMENT_COVERAGE_TO_COLOR_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_FRAGMENT_SHADER_BARYCENTRIC_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_FRAGMENT_SHADER_BARYCENTRIC_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_FRAGMENT_SHADING_RATE_ENUMS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_FRAGMENT_SHADING_RATE_ENUMS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_FRAMEBUFFER_MIXED_SAMPLES_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_FRAMEBUFFER_MIXED_SAMPLES_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_GEOMETRY_SHADER_PASSTHROUGH_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_GEOMETRY_SHADER_PASSTHROUGH_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_GLSL_SHADER_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_GLSL_SHADER_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_INHERITED_VIEWPORT_SCISSOR_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_INHERITED_VIEWPORT_SCISSOR_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_LINEAR_COLOR_ATTACHMENT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_LINEAR_COLOR_ATTACHMENT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_LOW_LATENCY2_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_LOW_LATENCY2_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_LOW_LATENCY_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_LOW_LATENCY_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_MEMORY_DECOMPRESSION_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_MEMORY_DECOMPRESSION_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_MESH_SHADER_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_MESH_SHADER_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_OPTICAL_FLOW_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_OPTICAL_FLOW_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_PER_STAGE_DESCRIPTOR_SET_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_PER_STAGE_DESCRIPTOR_SET_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_PRESENT_BARRIER_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_PRESENT_BARRIER_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_RAW_ACCESS_CHAINS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_RAW_ACCESS_CHAINS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_RAY_TRACING_INVOCATION_REORDER_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_RAY_TRACING_INVOCATION_REORDER_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_RAY_TRACING_MOTION_BLUR_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_RAY_TRACING_MOTION_BLUR_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_RAY_TRACING_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_RAY_TRACING_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_RAY_TRACING_VALIDATION_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_RAY_TRACING_VALIDATION_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_REPRESENTATIVE_FRAGMENT_TEST_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_REPRESENTATIVE_FRAGMENT_TEST_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_SAMPLE_MASK_OVERRIDE_COVERAGE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_SAMPLE_MASK_OVERRIDE_COVERAGE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_SCISSOR_EXCLUSIVE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_SCISSOR_EXCLUSIVE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_SHADER_ATOMIC_FLOAT16_VECTOR_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_SHADER_ATOMIC_FLOAT16_VECTOR_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_SHADER_IMAGE_FOOTPRINT_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_SHADER_IMAGE_FOOTPRINT_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_SHADER_SM_BUILTINS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_SHADER_SM_BUILTINS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_SHADER_SUBGROUP_PARTITIONED_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_SHADER_SUBGROUP_PARTITIONED_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_SHADING_RATE_IMAGE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_SHADING_RATE_IMAGE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_VIEWPORT_ARRAY2_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_VIEWPORT_ARRAY2_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_VIEWPORT_SWIZZLE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_VIEWPORT_SWIZZLE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::NV_WIN32_KEYED_MUTEX_NAME

*Constant*: `&CStr`



## ash::vk::extensions::NV_WIN32_KEYED_MUTEX_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::PFN_vkAcquireDrmDisplayEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkAcquireFullScreenExclusiveModeEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkAcquireImageANDROID

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkAcquireNextImage2KHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkAcquireNextImageKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkAcquirePerformanceConfigurationINTEL

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkAcquireProfilingLockKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkAcquireWinrtDisplayNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkAcquireXlibDisplayEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkBindAccelerationStructureMemoryNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkBindBufferMemory2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkBindImageMemory2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkBindOpticalFlowSessionImageNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkBindVideoSessionMemoryKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkBuildAccelerationStructuresKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkBuildMicromapsEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdBeginConditionalRenderingEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdBeginDebugUtilsLabelEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdBeginQueryIndexedEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdBeginRenderPass2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdBeginRendering

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdBeginTransformFeedbackEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdBeginVideoCodingKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdBindDescriptorBufferEmbeddedSamplers2EXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdBindDescriptorBufferEmbeddedSamplersEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdBindDescriptorBuffersEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdBindDescriptorSets2KHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdBindIndexBuffer2KHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdBindInvocationMaskHUAWEI

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdBindPipelineShaderGroupNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdBindShadersEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdBindShadingRateImageNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdBindTransformFeedbackBuffersEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdBindVertexBuffers2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdBlitImage2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdBuildAccelerationStructureNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdBuildAccelerationStructuresIndirectKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdBuildAccelerationStructuresKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdBuildMicromapsEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdControlVideoCodingKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdCopyAccelerationStructureKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdCopyAccelerationStructureNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdCopyAccelerationStructureToMemoryKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdCopyBuffer2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdCopyBufferToImage2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdCopyImage2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdCopyImageToBuffer2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdCopyMemoryIndirectNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdCopyMemoryToAccelerationStructureKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdCopyMemoryToImageIndirectNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdCopyMemoryToMicromapEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdCopyMicromapEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdCopyMicromapToMemoryEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdCuLaunchKernelNVX

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdCudaLaunchKernelNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdDebugMarkerBeginEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdDebugMarkerEndEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdDebugMarkerInsertEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdDecodeVideoKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdDecompressMemoryIndirectCountNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdDecompressMemoryNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdDispatchBase

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdDispatchGraphAMDX

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdDispatchGraphIndirectAMDX

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdDispatchGraphIndirectCountAMDX

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdDrawClusterHUAWEI

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdDrawClusterIndirectHUAWEI

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdDrawIndexedIndirectCount

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdDrawIndirectByteCountEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdDrawIndirectCount

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdDrawMeshTasksEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdDrawMeshTasksIndirectCountEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdDrawMeshTasksIndirectCountNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdDrawMeshTasksIndirectEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdDrawMeshTasksIndirectNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdDrawMeshTasksNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdDrawMultiEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdDrawMultiIndexedEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdEncodeVideoKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdEndConditionalRenderingEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdEndDebugUtilsLabelEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdEndQueryIndexedEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdEndRenderPass2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdEndRendering

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdEndTransformFeedbackEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdEndVideoCodingKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdExecuteGeneratedCommandsNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdInitializeGraphScratchMemoryAMDX

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdInsertDebugUtilsLabelEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdNextSubpass2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdOpticalFlowExecuteNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdPipelineBarrier2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdPreprocessGeneratedCommandsNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdPushConstants2KHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdPushDescriptorSet2KHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdPushDescriptorSetKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdPushDescriptorSetWithTemplate2KHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdPushDescriptorSetWithTemplateKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdResetEvent2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdResolveImage2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetAlphaToCoverageEnableEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetAlphaToOneEnableEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetAttachmentFeedbackLoopEnableEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetCheckpointNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetCoarseSampleOrderNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetColorBlendAdvancedEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetColorBlendEnableEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetColorBlendEquationEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetColorWriteEnableEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetColorWriteMaskEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetConservativeRasterizationModeEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetCoverageModulationModeNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetCoverageModulationTableEnableNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetCoverageModulationTableNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetCoverageReductionModeNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetCoverageToColorEnableNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetCoverageToColorLocationNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetCullMode

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetDepthBias2EXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetDepthBiasEnable

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetDepthBoundsTestEnable

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetDepthClampEnableEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetDepthClipEnableEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetDepthClipNegativeOneToOneEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetDepthCompareOp

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetDepthTestEnable

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetDepthWriteEnable

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetDescriptorBufferOffsets2EXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetDescriptorBufferOffsetsEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetDeviceMask

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetDiscardRectangleEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetDiscardRectangleEnableEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetDiscardRectangleModeEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetEvent2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetExclusiveScissorEnableNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetExclusiveScissorNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetExtraPrimitiveOverestimationSizeEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetFragmentShadingRateEnumNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetFragmentShadingRateKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetFrontFace

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetLineRasterizationModeEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetLineStippleEnableEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetLineStippleKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetLogicOpEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetLogicOpEnableEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetPatchControlPointsEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetPerformanceMarkerINTEL

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetPerformanceOverrideINTEL

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetPerformanceStreamMarkerINTEL

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetPolygonModeEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetPrimitiveRestartEnable

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetPrimitiveTopology

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetProvokingVertexModeEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetRasterizationSamplesEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetRasterizationStreamEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetRasterizerDiscardEnable

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetRayTracingPipelineStackSizeKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetRenderingAttachmentLocationsKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetRenderingInputAttachmentIndicesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetRepresentativeFragmentTestEnableNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetSampleLocationsEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetSampleLocationsEnableEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetSampleMaskEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetScissorWithCount

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetShadingRateImageEnableNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetStencilOp

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetStencilTestEnable

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetTessellationDomainOriginEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetVertexInputEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetViewportShadingRatePaletteNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetViewportSwizzleNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetViewportWScalingEnableNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetViewportWScalingNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSetViewportWithCount

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdSubpassShadingHUAWEI

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdTraceRaysIndirect2KHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdTraceRaysIndirectKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdTraceRaysKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdTraceRaysNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdUpdatePipelineIndirectBufferNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdWaitEvents2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdWriteAccelerationStructuresPropertiesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdWriteAccelerationStructuresPropertiesNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdWriteBufferMarker2AMD

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdWriteBufferMarkerAMD

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdWriteMicromapsPropertiesEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCmdWriteTimestamp2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCompileDeferredNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCopyAccelerationStructureKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCopyAccelerationStructureToMemoryKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCopyImageToImageEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCopyImageToMemoryEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCopyMemoryToAccelerationStructureKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCopyMemoryToImageEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCopyMemoryToMicromapEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCopyMicromapEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCopyMicromapToMemoryEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateAccelerationStructureKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateAccelerationStructureNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateAndroidSurfaceKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateBufferCollectionFUCHSIA

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateCuFunctionNVX

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateCuModuleNVX

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateCudaFunctionNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateCudaModuleNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateDebugReportCallbackEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateDebugUtilsMessengerEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateDeferredOperationKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateDescriptorUpdateTemplate

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateDirectFBSurfaceEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateDisplayModeKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateDisplayPlaneSurfaceKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateExecutionGraphPipelinesAMDX

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateHeadlessSurfaceEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateIOSSurfaceMVK

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateImagePipeSurfaceFUCHSIA

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateIndirectCommandsLayoutNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateMacOSSurfaceMVK

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateMetalSurfaceEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateMicromapEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateOpticalFlowSessionNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreatePrivateDataSlot

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateRayTracingPipelinesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateRayTracingPipelinesNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateRenderPass2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateSamplerYcbcrConversion

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateScreenSurfaceQNX

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateShadersEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateSharedSwapchainsKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateStreamDescriptorSurfaceGGP

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateSwapchainKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateValidationCacheEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateViSurfaceNN

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateVideoSessionKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateVideoSessionParametersKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateWaylandSurfaceKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateWin32SurfaceKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateXcbSurfaceKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkCreateXlibSurfaceKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDebugMarkerSetObjectNameEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDebugMarkerSetObjectTagEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDebugReportMessageEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDeferredOperationJoinKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDestroyAccelerationStructureKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDestroyAccelerationStructureNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDestroyBufferCollectionFUCHSIA

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDestroyCuFunctionNVX

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDestroyCuModuleNVX

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDestroyCudaFunctionNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDestroyCudaModuleNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDestroyDebugReportCallbackEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDestroyDebugUtilsMessengerEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDestroyDeferredOperationKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDestroyDescriptorUpdateTemplate

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDestroyIndirectCommandsLayoutNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDestroyMicromapEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDestroyOpticalFlowSessionNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDestroyPrivateDataSlot

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDestroySamplerYcbcrConversion

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDestroyShaderEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDestroySurfaceKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDestroySwapchainKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDestroyValidationCacheEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDestroyVideoSessionKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDestroyVideoSessionParametersKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkDisplayPowerControlEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkEnumeratePhysicalDeviceGroups

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkEnumeratePhysicalDeviceQueueFamilyPerformanceQueryCountersKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkExportMetalObjectsEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetAccelerationStructureBuildSizesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetAccelerationStructureDeviceAddressKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetAccelerationStructureHandleNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetAccelerationStructureMemoryRequirementsNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetAccelerationStructureOpaqueCaptureDescriptorDataEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetAndroidHardwareBufferPropertiesANDROID

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetBufferCollectionPropertiesFUCHSIA

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetBufferDeviceAddress

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetBufferMemoryRequirements2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetBufferOpaqueCaptureAddress

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetBufferOpaqueCaptureDescriptorDataEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetCalibratedTimestampsKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetCudaModuleCacheNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDeferredOperationMaxConcurrencyKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDeferredOperationResultKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDescriptorEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDescriptorSetHostMappingVALVE

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDescriptorSetLayoutBindingOffsetEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDescriptorSetLayoutHostMappingInfoVALVE

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDescriptorSetLayoutSizeEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDescriptorSetLayoutSupport

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDeviceAccelerationStructureCompatibilityKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDeviceBufferMemoryRequirements

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDeviceFaultInfoEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDeviceGroupPeerMemoryFeatures

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDeviceGroupPresentCapabilitiesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDeviceGroupSurfacePresentModes2EXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDeviceGroupSurfacePresentModesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDeviceImageMemoryRequirements

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDeviceImageSparseMemoryRequirements

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDeviceImageSubresourceLayoutKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDeviceMemoryOpaqueCaptureAddress

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDeviceMicromapCompatibilityEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDeviceSubpassShadingMaxWorkgroupSizeHUAWEI

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDisplayModeProperties2KHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDisplayModePropertiesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDisplayPlaneCapabilities2KHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDisplayPlaneCapabilitiesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDisplayPlaneSupportedDisplaysKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDrmDisplayEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetDynamicRenderingTilePropertiesQCOM

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetEncodedVideoSessionParametersKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetExecutionGraphPipelineNodeIndexAMDX

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetExecutionGraphPipelineScratchSizeAMDX

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetFenceFdKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetFenceWin32HandleKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetFramebufferTilePropertiesQCOM

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetGeneratedCommandsMemoryRequirementsNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetImageDrmFormatModifierPropertiesEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetImageMemoryRequirements2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetImageOpaqueCaptureDescriptorDataEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetImageSparseMemoryRequirements2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetImageSubresourceLayout2KHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetImageViewAddressNVX

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetImageViewHandleNVX

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetImageViewOpaqueCaptureDescriptorDataEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetLatencyTimingsNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetMemoryAndroidHardwareBufferANDROID

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetMemoryFdKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetMemoryFdPropertiesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetMemoryHostPointerPropertiesEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetMemoryRemoteAddressNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetMemoryWin32HandleKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetMemoryWin32HandleNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetMemoryWin32HandlePropertiesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetMemoryZirconHandleFUCHSIA

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetMemoryZirconHandlePropertiesFUCHSIA

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetMicromapBuildSizesEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPastPresentationTimingGOOGLE

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPerformanceParameterINTEL

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceCalibrateableTimeDomainsKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceCooperativeMatrixPropertiesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceCooperativeMatrixPropertiesNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceDirectFBPresentationSupportEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceDisplayPlaneProperties2KHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceDisplayPlanePropertiesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceDisplayProperties2KHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceDisplayPropertiesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceExternalBufferProperties

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceExternalFenceProperties

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceExternalImageFormatPropertiesNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceExternalSemaphoreProperties

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceFeatures2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceFormatProperties2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceFragmentShadingRatesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceImageFormatProperties2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceMemoryProperties2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceMultisamplePropertiesEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceOpticalFlowImageFormatsNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDevicePresentRectanglesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceProperties2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceQueueFamilyPerformanceQueryPassesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceQueueFamilyProperties2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceScreenPresentationSupportQNX

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceSparseImageFormatProperties2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceSupportedFramebufferMixedSamplesCombinationsNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceSurfaceCapabilities2EXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceSurfaceCapabilities2KHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceSurfaceCapabilitiesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceSurfaceFormats2KHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceSurfaceFormatsKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceSurfacePresentModes2EXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceSurfacePresentModesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceSurfaceSupportKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceToolProperties

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceVideoCapabilitiesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceVideoEncodeQualityLevelPropertiesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceVideoFormatPropertiesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceWaylandPresentationSupportKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceWin32PresentationSupportKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceXcbPresentationSupportKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPhysicalDeviceXlibPresentationSupportKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPipelineExecutableInternalRepresentationsKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPipelineExecutablePropertiesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPipelineExecutableStatisticsKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPipelineIndirectDeviceAddressNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPipelineIndirectMemoryRequirementsNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPipelinePropertiesEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetPrivateData

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetQueueCheckpointData2NV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetQueueCheckpointDataNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetRandROutputDisplayEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetRayTracingCaptureReplayShaderGroupHandlesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetRayTracingShaderGroupHandlesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetRayTracingShaderGroupStackSizeKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetRefreshCycleDurationGOOGLE

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetRenderingAreaGranularityKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetSamplerOpaqueCaptureDescriptorDataEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetScreenBufferPropertiesQNX

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetSemaphoreCounterValue

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetSemaphoreFdKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetSemaphoreWin32HandleKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetSemaphoreZirconHandleFUCHSIA

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetShaderBinaryDataEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetShaderInfoAMD

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetShaderModuleCreateInfoIdentifierEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetShaderModuleIdentifierEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetSwapchainCounterEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetSwapchainGrallocUsage2ANDROID

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetSwapchainGrallocUsageANDROID

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetSwapchainImagesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetSwapchainStatusKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetValidationCacheDataEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetVideoSessionMemoryRequirementsKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkGetWinrtDisplayNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkImportFenceFdKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkImportFenceWin32HandleKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkImportSemaphoreFdKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkImportSemaphoreWin32HandleKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkImportSemaphoreZirconHandleFUCHSIA

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkInitializePerformanceApiINTEL

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkLatencySleepNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkMapMemory2KHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkMergeValidationCachesEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkQueueBeginDebugUtilsLabelEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkQueueEndDebugUtilsLabelEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkQueueInsertDebugUtilsLabelEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkQueueNotifyOutOfBandNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkQueuePresentKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkQueueSetPerformanceConfigurationINTEL

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkQueueSignalReleaseImageANDROID

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkQueueSubmit2

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkRegisterDeviceEventEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkRegisterDisplayEventEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkReleaseDisplayEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkReleaseFullScreenExclusiveModeEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkReleasePerformanceConfigurationINTEL

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkReleaseProfilingLockKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkReleaseSwapchainImagesEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkResetQueryPool

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkSetBufferCollectionBufferConstraintsFUCHSIA

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkSetBufferCollectionImageConstraintsFUCHSIA

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkSetDebugUtilsObjectNameEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkSetDebugUtilsObjectTagEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkSetDeviceMemoryPriorityEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkSetHdrMetadataEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkSetLatencyMarkerNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkSetLatencySleepModeNV

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkSetLocalDimmingAMD

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkSetPrivateData

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkSignalSemaphore

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkSubmitDebugUtilsMessageEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkTransitionImageLayoutEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkTrimCommandPool

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkUninitializePerformanceApiINTEL

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkUnmapMemory2KHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkUpdateDescriptorSetWithTemplate

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkUpdateVideoSessionParametersKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkWaitForPresentKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkWaitSemaphores

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkWriteAccelerationStructuresPropertiesKHR

*Type Alias*: `fn(...)`



## ash::vk::extensions::PFN_vkWriteMicromapsPropertiesEXT

*Type Alias*: `fn(...)`



## ash::vk::extensions::QCOM_FILTER_CUBIC_CLAMP_NAME

*Constant*: `&CStr`



## ash::vk::extensions::QCOM_FILTER_CUBIC_CLAMP_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::QCOM_FILTER_CUBIC_WEIGHTS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::QCOM_FILTER_CUBIC_WEIGHTS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::QCOM_FRAGMENT_DENSITY_MAP_OFFSET_NAME

*Constant*: `&CStr`



## ash::vk::extensions::QCOM_FRAGMENT_DENSITY_MAP_OFFSET_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::QCOM_IMAGE_PROCESSING2_NAME

*Constant*: `&CStr`



## ash::vk::extensions::QCOM_IMAGE_PROCESSING2_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::QCOM_IMAGE_PROCESSING_NAME

*Constant*: `&CStr`



## ash::vk::extensions::QCOM_IMAGE_PROCESSING_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::QCOM_MULTIVIEW_PER_VIEW_RENDER_AREAS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::QCOM_MULTIVIEW_PER_VIEW_RENDER_AREAS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::QCOM_MULTIVIEW_PER_VIEW_VIEWPORTS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::QCOM_MULTIVIEW_PER_VIEW_VIEWPORTS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::QCOM_RENDER_PASS_SHADER_RESOLVE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::QCOM_RENDER_PASS_SHADER_RESOLVE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::QCOM_RENDER_PASS_STORE_OPS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::QCOM_RENDER_PASS_STORE_OPS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::QCOM_RENDER_PASS_TRANSFORM_NAME

*Constant*: `&CStr`



## ash::vk::extensions::QCOM_RENDER_PASS_TRANSFORM_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::QCOM_ROTATED_COPY_COMMANDS_NAME

*Constant*: `&CStr`



## ash::vk::extensions::QCOM_ROTATED_COPY_COMMANDS_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::QCOM_TILE_PROPERTIES_NAME

*Constant*: `&CStr`



## ash::vk::extensions::QCOM_TILE_PROPERTIES_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::QCOM_YCBCR_DEGAMMA_NAME

*Constant*: `&CStr`



## ash::vk::extensions::QCOM_YCBCR_DEGAMMA_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::QNX_EXTERNAL_MEMORY_SCREEN_BUFFER_NAME

*Constant*: `&CStr`



## ash::vk::extensions::QNX_EXTERNAL_MEMORY_SCREEN_BUFFER_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::QNX_SCREEN_SURFACE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::QNX_SCREEN_SURFACE_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::SEC_AMIGO_PROFILING_NAME

*Constant*: `&CStr`



## ash::vk::extensions::SEC_AMIGO_PROFILING_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::VALVE_DESCRIPTOR_SET_HOST_MAPPING_NAME

*Constant*: `&CStr`



## ash::vk::extensions::VALVE_DESCRIPTOR_SET_HOST_MAPPING_SPEC_VERSION

*Constant*: `u32`



## ash::vk::extensions::VALVE_MUTABLE_DESCRIPTOR_TYPE_NAME

*Constant*: `&CStr`



## ash::vk::extensions::VALVE_MUTABLE_DESCRIPTOR_TYPE_SPEC_VERSION

*Constant*: `u32`



