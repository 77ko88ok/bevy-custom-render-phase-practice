**spirv**

# Module: spirv

## Contents

**Structs**

- [`CooperativeMatrixOperands`](#cooperativematrixoperands) - SPIR-V operand kind: [CooperativeMatrixOperands](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_cooperative_matrix_operands_a_cooperative_matrix_operands)
- [`CooperativeMatrixReduce`](#cooperativematrixreduce) - SPIR-V operand kind: [CooperativeMatrixReduce](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_cooperative_matrix_reduce_a_cooperative_matrix_reduce)
- [`FPFastMathMode`](#fpfastmathmode) - SPIR-V operand kind: [FPFastMathMode](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_fp_fast_math_mode_a_fp_fast_math_mode)
- [`FragmentShadingRate`](#fragmentshadingrate) - SPIR-V operand kind: [FragmentShadingRate](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_fragment_shading_rate_a_fragment_shading_rate)
- [`FunctionControl`](#functioncontrol) - SPIR-V operand kind: [FunctionControl](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_function_control_a_function_control)
- [`ImageOperands`](#imageoperands) - SPIR-V operand kind: [ImageOperands](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_image_operands_a_image_operands)
- [`KernelProfilingInfo`](#kernelprofilinginfo) - SPIR-V operand kind: [KernelProfilingInfo](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_kernel_profiling_info_a_kernel_profiling_info)
- [`LoopControl`](#loopcontrol) - SPIR-V operand kind: [LoopControl](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_loop_control_a_loop_control)
- [`MatrixMultiplyAccumulateOperands`](#matrixmultiplyaccumulateoperands) - SPIR-V operand kind: [MatrixMultiplyAccumulateOperands](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_matrix_multiply_accumulate_operands_a_matrix_multiply_accumulate_operands)
- [`MemoryAccess`](#memoryaccess) - SPIR-V operand kind: [MemoryAccess](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_memory_access_a_memory_access)
- [`MemorySemantics`](#memorysemantics) - SPIR-V operand kind: [MemorySemantics](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_memory_semantics_a_memory_semantics)
- [`RawAccessChainOperands`](#rawaccesschainoperands) - SPIR-V operand kind: [RawAccessChainOperands](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_raw_access_chain_operands_a_raw_access_chain_operands)
- [`RayFlags`](#rayflags) - SPIR-V operand kind: [RayFlags](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_ray_flags_a_ray_flags)
- [`SelectionControl`](#selectioncontrol) - SPIR-V operand kind: [SelectionControl](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_selection_control_a_selection_control)
- [`TensorAddressingOperands`](#tensoraddressingoperands) - SPIR-V operand kind: [TensorAddressingOperands](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_tensor_addressing_operands_a_tensor_addressing_operands)
- [`TensorOperands`](#tensoroperands) - SPIR-V operand kind: [TensorOperands](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_tensor_operands_a_tensor_operands)

**Enums**

- [`AccessQualifier`](#accessqualifier) - SPIR-V operand kind: [AccessQualifier](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_access_qualifier_a_access_qualifier)
- [`AddressingModel`](#addressingmodel) - SPIR-V operand kind: [AddressingModel](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_addressing_model_a_addressing_model)
- [`ArmMotionEngine100Op`](#armmotionengine100op) - [Arm.MotionEngine.100](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.arm.motion-engine.100.grammar.json) extended instruction opcode
- [`BuiltIn`](#builtin) - SPIR-V operand kind: [BuiltIn](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_built_in_a_built_in)
- [`Capability`](#capability) - SPIR-V operand kind: [Capability](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_capability_a_capability)
- [`ComponentType`](#componenttype) - SPIR-V operand kind: [ComponentType](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_component_type_a_component_type)
- [`CooperativeMatrixLayout`](#cooperativematrixlayout) - SPIR-V operand kind: [CooperativeMatrixLayout](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_cooperative_matrix_layout_a_cooperative_matrix_layout)
- [`CooperativeMatrixUse`](#cooperativematrixuse) - SPIR-V operand kind: [CooperativeMatrixUse](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_cooperative_matrix_use_a_cooperative_matrix_use)
- [`CooperativeVectorMatrixLayout`](#cooperativevectormatrixlayout) - SPIR-V operand kind: [CooperativeVectorMatrixLayout](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_cooperative_vector_matrix_layout_a_cooperative_vector_matrix_layout)
- [`DebuginfoOp`](#debuginfoop) - [DebugInfo](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.debuginfo.grammar.json) extended instruction opcode
- [`Decoration`](#decoration) - SPIR-V operand kind: [Decoration](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_decoration_a_decoration)
- [`Dim`](#dim) - SPIR-V operand kind: [Dim](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_dim_a_dim)
- [`ExecutionMode`](#executionmode) - SPIR-V operand kind: [ExecutionMode](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_execution_mode_a_execution_mode)
- [`ExecutionModel`](#executionmodel) - SPIR-V operand kind: [ExecutionModel](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_execution_model_a_execution_model)
- [`FPDenormMode`](#fpdenormmode) - SPIR-V operand kind: [FPDenormMode](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_fp_denorm_mode_a_fp_denorm_mode)
- [`FPEncoding`](#fpencoding) - SPIR-V operand kind: [FPEncoding](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_fp_encoding_a_fp_encoding)
- [`FPOperationMode`](#fpoperationmode) - SPIR-V operand kind: [FPOperationMode](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_fp_operation_mode_a_fp_operation_mode)
- [`FPRoundingMode`](#fproundingmode) - SPIR-V operand kind: [FPRoundingMode](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_fp_rounding_mode_a_fp_rounding_mode)
- [`FunctionParameterAttribute`](#functionparameterattribute) - SPIR-V operand kind: [FunctionParameterAttribute](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_function_parameter_attribute_a_function_parameter_attribute)
- [`GlslStd450Op`](#glslstd450op) - [GLSL.std.450](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.glsl.std.450.grammar.json) extended instruction opcode
- [`GroupOperation`](#groupoperation) - SPIR-V operand kind: [GroupOperation](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_group_operation_a_group_operation)
- [`HostAccessQualifier`](#hostaccessqualifier) - SPIR-V operand kind: [HostAccessQualifier](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_host_access_qualifier_a_host_access_qualifier)
- [`ImageChannelDataType`](#imagechanneldatatype) - SPIR-V operand kind: [ImageChannelDataType](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_image_channel_data_type_a_image_channel_data_type)
- [`ImageChannelOrder`](#imagechannelorder) - SPIR-V operand kind: [ImageChannelOrder](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_image_channel_order_a_image_channel_order)
- [`ImageFormat`](#imageformat) - SPIR-V operand kind: [ImageFormat](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_image_format_a_image_format)
- [`InitializationModeQualifier`](#initializationmodequalifier) - SPIR-V operand kind: [InitializationModeQualifier](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_initialization_mode_qualifier_a_initialization_mode_qualifier)
- [`KernelEnqueueFlags`](#kernelenqueueflags) - SPIR-V operand kind: [KernelEnqueueFlags](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_kernel_enqueue_flags_a_kernel_enqueue_flags)
- [`LinkageType`](#linkagetype) - SPIR-V operand kind: [LinkageType](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_linkage_type_a_linkage_type)
- [`LoadCacheControl`](#loadcachecontrol) - SPIR-V operand kind: [LoadCacheControl](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_load_cache_control_a_load_cache_control)
- [`MemoryModel`](#memorymodel) - SPIR-V operand kind: [MemoryModel](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_memory_model_a_memory_model)
- [`NamedMaximumNumberOfRegisters`](#namedmaximumnumberofregisters) - SPIR-V operand kind: [NamedMaximumNumberOfRegisters](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_named_maximum_number_of_registers_a_named_maximum_number_of_registers)
- [`NonsemanticClspvreflectionOp`](#nonsemanticclspvreflectionop) - [NonSemantic.ClspvReflection](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.nonsemantic.clspvreflection.grammar.json) extended instruction opcode
- [`NonsemanticDebugbreakOp`](#nonsemanticdebugbreakop) - [NonSemantic.DebugBreak](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.nonsemantic.debugbreak.grammar.json) extended instruction opcode
- [`NonsemanticDebugprintfOp`](#nonsemanticdebugprintfop) - [NonSemantic.DebugPrintf](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.nonsemantic.debugprintf.grammar.json) extended instruction opcode
- [`NonsemanticShaderDebuginfo100Op`](#nonsemanticshaderdebuginfo100op) - [NonSemantic.Shader.DebugInfo.100](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.nonsemantic.shader.debuginfo.100.grammar.json) extended instruction opcode
- [`NonsemanticVkspreflectionOp`](#nonsemanticvkspreflectionop) - [NonSemantic.VkspReflection](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.nonsemantic.vkspreflection.grammar.json) extended instruction opcode
- [`Op`](#op) - SPIR-V [instructions](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_instructions_a_instructions) opcodes
- [`OpenclDebuginfo100Op`](#opencldebuginfo100op) - [OpenCL.DebugInfo.100](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.opencl.debuginfo.100.grammar.json) extended instruction opcode
- [`OpenclStd100Op`](#openclstd100op) - [OpenCL.std](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.opencl.std.100.grammar.json) extended instruction opcode
- [`OverflowModes`](#overflowmodes) - SPIR-V operand kind: [OverflowModes](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_overflow_modes_a_overflow_modes)
- [`PackedVectorFormat`](#packedvectorformat) - SPIR-V operand kind: [PackedVectorFormat](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_packed_vector_format_a_packed_vector_format)
- [`QuantizationModes`](#quantizationmodes) - SPIR-V operand kind: [QuantizationModes](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_quantization_modes_a_quantization_modes)
- [`RayQueryCandidateIntersectionType`](#rayquerycandidateintersectiontype) - SPIR-V operand kind: [RayQueryCandidateIntersectionType](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_ray_query_candidate_intersection_type_a_ray_query_candidate_intersection_type)
- [`RayQueryCommittedIntersectionType`](#rayquerycommittedintersectiontype) - SPIR-V operand kind: [RayQueryCommittedIntersectionType](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_ray_query_committed_intersection_type_a_ray_query_committed_intersection_type)
- [`RayQueryIntersection`](#rayqueryintersection) - SPIR-V operand kind: [RayQueryIntersection](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_ray_query_intersection_a_ray_query_intersection)
- [`SamplerAddressingMode`](#sampleraddressingmode) - SPIR-V operand kind: [SamplerAddressingMode](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_sampler_addressing_mode_a_sampler_addressing_mode)
- [`SamplerFilterMode`](#samplerfiltermode) - SPIR-V operand kind: [SamplerFilterMode](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_sampler_filter_mode_a_sampler_filter_mode)
- [`Scope`](#scope) - SPIR-V operand kind: [Scope](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_scope_a_scope)
- [`SourceLanguage`](#sourcelanguage) - SPIR-V operand kind: [SourceLanguage](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_source_language_a_source_language)
- [`SpvAmdGcnShaderOp`](#spvamdgcnshaderop) - [SPV_AMD_gcn_shader](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.spv-amd-gcn-shader.grammar.json) extended instruction opcode
- [`SpvAmdShaderBallotOp`](#spvamdshaderballotop) - [SPV_AMD_shader_ballot](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.spv-amd-shader-ballot.grammar.json) extended instruction opcode
- [`SpvAmdShaderExplicitVertexParameterOp`](#spvamdshaderexplicitvertexparameterop) - [SPV_AMD_shader_explicit_vertex_parameter](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.spv-amd-shader-explicit-vertex-parameter.grammar.json) extended instruction opcode
- [`SpvAmdShaderTrinaryMinmaxOp`](#spvamdshadertrinaryminmaxop) - [SPV_AMD_shader_trinary_minmax](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.spv-amd-shader-trinary-minmax.grammar.json) extended instruction opcode
- [`StorageClass`](#storageclass) - SPIR-V operand kind: [StorageClass](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_storage_class_a_storage_class)
- [`StoreCacheControl`](#storecachecontrol) - SPIR-V operand kind: [StoreCacheControl](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_store_cache_control_a_store_cache_control)
- [`TensorClampMode`](#tensorclampmode) - SPIR-V operand kind: [TensorClampMode](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_tensor_clamp_mode_a_tensor_clamp_mode)
- [`Tosa0010001Op`](#tosa0010001op) - [TOSA.001000.1](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.tosa.001000.1.grammar.json) extended instruction opcode

**Constants**

- [`MAGIC_NUMBER`](#magic_number)
- [`MAJOR_VERSION`](#major_version)
- [`MINOR_VERSION`](#minor_version)
- [`REVISION`](#revision)

**Type Aliases**

- [`Word`](#word)

---

## spirv::AccessQualifier

*Enum*

SPIR-V operand kind: [AccessQualifier](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_access_qualifier_a_access_qualifier)

**Variants:**
- `ReadOnly`
- `WriteOnly`
- `ReadWrite`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## spirv::AddressingModel

*Enum*

SPIR-V operand kind: [AddressingModel](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_addressing_model_a_addressing_model)

**Variants:**
- `Logical`
- `Physical32`
- `Physical64`
- `PhysicalStorageBuffer64`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## spirv::ArmMotionEngine100Op

*Enum*

[Arm.MotionEngine.100](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.arm.motion-engine.100.grammar.json) extended instruction opcode

**Variants:**
- `MIN_SAD`
- `MIN_SAD_COST`
- `RAW_SAD`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::BuiltIn

*Enum*

SPIR-V operand kind: [BuiltIn](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_built_in_a_built_in)

**Variants:**
- `Position`
- `PointSize`
- `ClipDistance`
- `CullDistance`
- `VertexId`
- `InstanceId`
- `PrimitiveId`
- `InvocationId`
- `Layer`
- `ViewportIndex`
- `TessLevelOuter`
- `TessLevelInner`
- `TessCoord`
- `PatchVertices`
- `FragCoord`
- `PointCoord`
- `FrontFacing`
- `SampleId`
- `SamplePosition`
- `SampleMask`
- `FragDepth`
- `HelperInvocation`
- `NumWorkgroups`
- `WorkgroupSize`
- `WorkgroupId`
- `LocalInvocationId`
- `GlobalInvocationId`
- `LocalInvocationIndex`
- `WorkDim`
- `GlobalSize`
- `EnqueuedWorkgroupSize`
- `GlobalOffset`
- `GlobalLinearId`
- `SubgroupSize`
- `SubgroupMaxSize`
- `NumSubgroups`
- `NumEnqueuedSubgroups`
- `SubgroupId`
- `SubgroupLocalInvocationId`
- `VertexIndex`
- `InstanceIndex`
- `CoreIDARM`
- `CoreCountARM`
- `CoreMaxIDARM`
- `WarpIDARM`
- `WarpMaxIDARM`
- `SubgroupEqMask`
- `SubgroupGeMask`
- `SubgroupGtMask`
- `SubgroupLeMask`
- `SubgroupLtMask`
- `BaseVertex`
- `BaseInstance`
- `DrawIndex`
- `PrimitiveShadingRateKHR`
- `DeviceIndex`
- `ViewIndex`
- `ShadingRateKHR`
- `TileOffsetQCOM`
- `TileDimensionQCOM`
- `TileApronSizeQCOM`
- `BaryCoordNoPerspAMD`
- `BaryCoordNoPerspCentroidAMD`
- `BaryCoordNoPerspSampleAMD`
- `BaryCoordSmoothAMD`
- `BaryCoordSmoothCentroidAMD`
- `BaryCoordSmoothSampleAMD`
- `BaryCoordPullModelAMD`
- `FragStencilRefEXT`
- `RemainingRecursionLevelsAMDX`
- `ShaderIndexAMDX`
- `SamplerHeapEXT`
- `ResourceHeapEXT`
- `ViewportMaskNV`
- `SecondaryPositionNV`
- `SecondaryViewportMaskNV`
- `PositionPerViewNV`
- `ViewportMaskPerViewNV`
- `FullyCoveredEXT`
- `TaskCountNV`
- `PrimitiveCountNV`
- `PrimitiveIndicesNV`
- `ClipDistancePerViewNV`
- `CullDistancePerViewNV`
- `LayerPerViewNV`
- `MeshViewCountNV`
- `MeshViewIndicesNV`
- `BaryCoordKHR`
- `BaryCoordNoPerspKHR`
- `FragSizeEXT`
- `FragInvocationCountEXT`
- `PrimitivePointIndicesEXT`
- `PrimitiveLineIndicesEXT`
- `PrimitiveTriangleIndicesEXT`
- `CullPrimitiveEXT`
- `LaunchIdKHR`
- `LaunchSizeKHR`
- `WorldRayOriginKHR`
- `WorldRayDirectionKHR`
- `ObjectRayOriginKHR`
- `ObjectRayDirectionKHR`
- `RayTminKHR`
- `RayTmaxKHR`
- `InstanceCustomIndexKHR`
- `ObjectToWorldKHR`
- `WorldToObjectKHR`
- `HitTNV`
- `HitKindKHR`
- `CurrentRayTimeNV`
- `HitTriangleVertexPositionsKHR`
- `HitMicroTriangleVertexPositionsNV`
- `HitMicroTriangleVertexBarycentricsNV`
- `IncomingRayFlagsKHR`
- `RayGeometryIndexKHR`
- `HitIsSphereNV`
- `HitIsLSSNV`
- `HitSpherePositionNV`
- `WarpsPerSMNV`
- `SMCountNV`
- `WarpIDNV`
- `SMIDNV`
- `HitLSSPositionsNV`
- `HitKindFrontFacingMicroTriangleNV`
- `HitKindBackFacingMicroTriangleNV`
- `HitSphereRadiusNV`
- `HitLSSRadiiNV`
- `ClusterIDNV`
- `CullMaskKHR`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::Capability

*Enum*

SPIR-V operand kind: [Capability](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_capability_a_capability)

**Variants:**
- `Matrix`
- `Shader`
- `Geometry`
- `Tessellation`
- `Addresses`
- `Linkage`
- `Kernel`
- `Vector16`
- `Float16Buffer`
- `Float16`
- `Float64`
- `Int64`
- `Int64Atomics`
- `ImageBasic`
- `ImageReadWrite`
- `ImageMipmap`
- `Pipes`
- `Groups`
- `DeviceEnqueue`
- `LiteralSampler`
- `AtomicStorage`
- `Int16`
- `TessellationPointSize`
- `GeometryPointSize`
- `ImageGatherExtended`
- `StorageImageMultisample`
- `UniformBufferArrayDynamicIndexing`
- `SampledImageArrayDynamicIndexing`
- `StorageBufferArrayDynamicIndexing`
- `StorageImageArrayDynamicIndexing`
- `ClipDistance`
- `CullDistance`
- `ImageCubeArray`
- `SampleRateShading`
- `ImageRect`
- `SampledRect`
- `GenericPointer`
- `Int8`
- `InputAttachment`
- `SparseResidency`
- `MinLod`
- `Sampled1D`
- `Image1D`
- `SampledCubeArray`
- `SampledBuffer`
- `ImageBuffer`
- `ImageMSArray`
- `StorageImageExtendedFormats`
- `ImageQuery`
- `DerivativeControl`
- `InterpolationFunction`
- `TransformFeedback`
- `GeometryStreams`
- `StorageImageReadWithoutFormat`
- `StorageImageWriteWithoutFormat`
- `MultiViewport`
- `SubgroupDispatch`
- `NamedBarrier`
- `PipeStorage`
- `GroupNonUniform`
- `GroupNonUniformVote`
- `GroupNonUniformArithmetic`
- `GroupNonUniformBallot`
- `GroupNonUniformShuffle`
- `GroupNonUniformShuffleRelative`
- `GroupNonUniformClustered`
- `GroupNonUniformQuad`
- `ShaderLayer`
- `ShaderViewportIndex`
- `UniformDecoration`
- `CoreBuiltinsARM`
- `TileImageColorReadAccessEXT`
- `TileImageDepthReadAccessEXT`
- `TileImageStencilReadAccessEXT`
- `TensorsARM`
- `StorageTensorArrayDynamicIndexingARM`
- `StorageTensorArrayNonUniformIndexingARM`
- `GraphARM`
- `CooperativeMatrixLayoutsARM`
- `Float8EXT`
- `Float8CooperativeMatrixEXT`
- `FragmentShadingRateKHR`
- `SubgroupBallotKHR`
- `DrawParameters`
- `WorkgroupMemoryExplicitLayoutKHR`
- `WorkgroupMemoryExplicitLayout8BitAccessKHR`
- `WorkgroupMemoryExplicitLayout16BitAccessKHR`
- `SubgroupVoteKHR`
- `StorageBuffer16BitAccess`
- `UniformAndStorageBuffer16BitAccess`
- `StoragePushConstant16`
- `StorageInputOutput16`
- `DeviceGroup`
- `MultiView`
- `VariablePointersStorageBuffer`
- `VariablePointers`
- `AtomicStorageOps`
- `SampleMaskPostDepthCoverage`
- `StorageBuffer8BitAccess`
- `UniformAndStorageBuffer8BitAccess`
- `StoragePushConstant8`
- `DenormPreserve`
- `DenormFlushToZero`
- `SignedZeroInfNanPreserve`
- `RoundingModeRTE`
- `RoundingModeRTZ`
- `RayQueryProvisionalKHR`
- `RayQueryKHR`
- `UntypedPointersKHR`
- `RayTraversalPrimitiveCullingKHR`
- `RayTracingKHR`
- `TextureSampleWeightedQCOM`
- `TextureBoxFilterQCOM`
- `TextureBlockMatchQCOM`
- `TileShadingQCOM`
- `CooperativeMatrixConversionQCOM`
- `TextureBlockMatch2QCOM`
- `Float16ImageAMD`
- `ImageGatherBiasLodAMD`
- `FragmentMaskAMD`
- `StencilExportEXT`
- `ImageReadWriteLodAMD`
- `Int64ImageEXT`
- `ShaderClockKHR`
- `ShaderEnqueueAMDX`
- `QuadControlKHR`
- `Int4TypeINTEL`
- `Int4CooperativeMatrixINTEL`
- `BFloat16TypeKHR`
- `BFloat16DotProductKHR`
- `BFloat16CooperativeMatrixKHR`
- `DescriptorHeapEXT`
- `SampleMaskOverrideCoverageNV`
- `GeometryShaderPassthroughNV`
- `ShaderViewportIndexLayerEXT`
- `ShaderViewportMaskNV`
- `ShaderStereoViewNV`
- `PerViewAttributesNV`
- `FragmentFullyCoveredEXT`
- `MeshShadingNV`
- `ImageFootprintNV`
- `MeshShadingEXT`
- `FragmentBarycentricKHR`
- `ComputeDerivativeGroupQuadsKHR`
- `FragmentDensityEXT`
- `GroupNonUniformPartitionedEXT`
- `ShaderNonUniform`
- `RuntimeDescriptorArray`
- `InputAttachmentArrayDynamicIndexing`
- `UniformTexelBufferArrayDynamicIndexing`
- `StorageTexelBufferArrayDynamicIndexing`
- `UniformBufferArrayNonUniformIndexing`
- `SampledImageArrayNonUniformIndexing`
- `StorageBufferArrayNonUniformIndexing`
- `StorageImageArrayNonUniformIndexing`
- `InputAttachmentArrayNonUniformIndexing`
- `UniformTexelBufferArrayNonUniformIndexing`
- `StorageTexelBufferArrayNonUniformIndexing`
- `RayTracingPositionFetchKHR`
- `RayTracingNV`
- `RayTracingMotionBlurNV`
- `VulkanMemoryModel`
- `VulkanMemoryModelDeviceScope`
- `PhysicalStorageBufferAddresses`
- `ComputeDerivativeGroupLinearKHR`
- `RayTracingProvisionalKHR`
- `CooperativeMatrixNV`
- `FragmentShaderSampleInterlockEXT`
- `FragmentShaderShadingRateInterlockEXT`
- `ShaderSMBuiltinsNV`
- `FragmentShaderPixelInterlockEXT`
- `DemoteToHelperInvocation`
- `DisplacementMicromapNV`
- `RayTracingOpacityMicromapEXT`
- `ShaderInvocationReorderNV`
- `ShaderInvocationReorderEXT`
- `BindlessTextureNV`
- `RayQueryPositionFetchKHR`
- `CooperativeVectorNV`
- `AtomicFloat16VectorNV`
- `RayTracingDisplacementMicromapNV`
- `RawAccessChainsNV`
- `RayTracingSpheresGeometryNV`
- `RayTracingLinearSweptSpheresGeometryNV`
- `PushConstantBanksNV`
- `LongVectorEXT`
- `Shader64BitIndexingEXT`
- `CooperativeMatrixReductionsNV`
- `CooperativeMatrixConversionsNV`
- `CooperativeMatrixPerElementOperationsNV`
- `CooperativeMatrixTensorAddressingNV`
- `CooperativeMatrixBlockLoadsNV`
- `CooperativeVectorTrainingNV`
- `RayTracingClusterAccelerationStructureNV`
- `TensorAddressingNV`
- `SubgroupShuffleINTEL`
- `SubgroupBufferBlockIOINTEL`
- `SubgroupImageBlockIOINTEL`
- `SubgroupImageMediaBlockIOINTEL`
- `RoundToInfinityINTEL`
- `FloatingPointModeINTEL`
- `IntegerFunctions2INTEL`
- `FunctionPointersINTEL`
- `IndirectReferencesINTEL`
- `AsmINTEL`
- `AtomicFloat32MinMaxEXT`
- `AtomicFloat64MinMaxEXT`
- `AtomicFloat16MinMaxEXT`
- `VectorComputeINTEL`
- `VectorAnyINTEL`
- `ExpectAssumeKHR`
- `SubgroupAvcMotionEstimationINTEL`
- `SubgroupAvcMotionEstimationIntraINTEL`
- `SubgroupAvcMotionEstimationChromaINTEL`
- `VariableLengthArrayINTEL`
- `FunctionFloatControlINTEL`
- `FPGAMemoryAttributesALTERA`
- `FPFastMathModeINTEL`
- `ArbitraryPrecisionIntegersALTERA`
- `ArbitraryPrecisionFloatingPointALTERA`
- `UnstructuredLoopControlsINTEL`
- `FPGALoopControlsALTERA`
- `KernelAttributesINTEL`
- `FPGAKernelAttributesINTEL`
- `FPGAMemoryAccessesALTERA`
- `FPGAClusterAttributesALTERA`
- `LoopFuseALTERA`
- `FPGADSPControlALTERA`
- `MemoryAccessAliasingINTEL`
- `FPGAInvocationPipeliningAttributesALTERA`
- `FPGABufferLocationALTERA`
- `ArbitraryPrecisionFixedPointALTERA`
- `USMStorageClassesALTERA`
- `RuntimeAlignedAttributeALTERA`
- `IOPipesALTERA`
- `BlockingPipesALTERA`
- `FPGARegALTERA`
- `DotProductInputAll`
- `DotProductInput4x8Bit`
- `DotProductInput4x8BitPacked`
- `DotProduct`
- `RayCullMaskKHR`
- `CooperativeMatrixKHR`
- `ReplicatedCompositesEXT`
- `BitInstructions`
- `GroupNonUniformRotateKHR`
- `FloatControls2`
- `FMAKHR`
- `AtomicFloat32AddEXT`
- `AtomicFloat64AddEXT`
- `LongCompositesINTEL`
- `OptNoneEXT`
- `AtomicFloat16AddEXT`
- `DebugInfoModuleINTEL`
- `BFloat16ConversionINTEL`
- `SplitBarrierINTEL`
- `ArithmeticFenceEXT`
- `FPGAClusterAttributesV2ALTERA`
- `FPGAKernelAttributesv2INTEL`
- `TaskSequenceALTERA`
- `FPMaxErrorINTEL`
- `FPGALatencyControlALTERA`
- `FPGAArgumentInterfacesALTERA`
- `GlobalVariableHostAccessINTEL`
- `GlobalVariableFPGADecorationsALTERA`
- `SubgroupBufferPrefetchINTEL`
- `Subgroup2DBlockIOINTEL`
- `Subgroup2DBlockTransformINTEL`
- `Subgroup2DBlockTransposeINTEL`
- `SubgroupMatrixMultiplyAccumulateINTEL`
- `TernaryBitwiseFunctionINTEL`
- `UntypedVariableLengthArrayINTEL`
- `SpecConditionalINTEL`
- `FunctionVariantsINTEL`
- `GroupUniformArithmeticKHR`
- `TensorFloat32RoundingINTEL`
- `MaskedGatherScatterINTEL`
- `CacheControlsINTEL`
- `RegisterLimitsINTEL`
- `BindlessImagesINTEL`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## spirv::ComponentType

*Enum*

SPIR-V operand kind: [ComponentType](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_component_type_a_component_type)

**Variants:**
- `Float16NV`
- `Float32NV`
- `Float64NV`
- `SignedInt8NV`
- `SignedInt16NV`
- `SignedInt32NV`
- `SignedInt64NV`
- `UnsignedInt8NV`
- `UnsignedInt16NV`
- `UnsignedInt32NV`
- `UnsignedInt64NV`
- `SignedInt8PackedNV`
- `UnsignedInt8PackedNV`
- `FloatE4M3NV`
- `FloatE5M2NV`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::CooperativeMatrixLayout

*Enum*

SPIR-V operand kind: [CooperativeMatrixLayout](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_cooperative_matrix_layout_a_cooperative_matrix_layout)

**Variants:**
- `RowMajorKHR`
- `ColumnMajorKHR`
- `RowBlockedInterleavedARM`
- `ColumnBlockedInterleavedARM`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## spirv::CooperativeMatrixOperands

*Struct*

SPIR-V operand kind: [CooperativeMatrixOperands](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_cooperative_matrix_operands_a_cooperative_matrix_operands)

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<CooperativeMatrixOperands>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<CooperativeMatrixOperands>` - Yield a set of contained named flags values.

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **BitOr**
  - `fn bitor(self: Self, other: CooperativeMatrixOperands) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> CooperativeMatrixOperands`
  - `fn all_named() -> CooperativeMatrixOperands`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`



## spirv::CooperativeMatrixReduce

*Struct*

SPIR-V operand kind: [CooperativeMatrixReduce](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_cooperative_matrix_reduce_a_cooperative_matrix_reduce)

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<CooperativeMatrixReduce>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<CooperativeMatrixReduce>` - Yield a set of contained named flags values.

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: CooperativeMatrixReduce) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> CooperativeMatrixReduce`
  - `fn all_named() -> CooperativeMatrixReduce`



## spirv::CooperativeMatrixUse

*Enum*

SPIR-V operand kind: [CooperativeMatrixUse](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_cooperative_matrix_use_a_cooperative_matrix_use)

**Variants:**
- `MatrixAKHR`
- `MatrixBKHR`
- `MatrixAccumulatorKHR`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::CooperativeVectorMatrixLayout

*Enum*

SPIR-V operand kind: [CooperativeVectorMatrixLayout](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_cooperative_vector_matrix_layout_a_cooperative_vector_matrix_layout)

**Variants:**
- `RowMajorNV`
- `ColumnMajorNV`
- `InferencingOptimalNV`
- `TrainingOptimalNV`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::DebuginfoOp

*Enum*

[DebugInfo](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.debuginfo.grammar.json) extended instruction opcode

**Variants:**
- `DebugInfoNone`
- `DebugCompilationUnit`
- `DebugTypeBasic`
- `DebugTypePointer`
- `DebugTypeQualifier`
- `DebugTypeArray`
- `DebugTypeVector`
- `DebugTypedef`
- `DebugTypeFunction`
- `DebugTypeEnum`
- `DebugTypeComposite`
- `DebugTypeMember`
- `DebugTypeInheritance`
- `DebugTypePtrToMember`
- `DebugTypeTemplate`
- `DebugTypeTemplateParameter`
- `DebugTypeTemplateTemplateParameter`
- `DebugTypeTemplateParameterPack`
- `DebugGlobalVariable`
- `DebugFunctionDeclaration`
- `DebugFunction`
- `DebugLexicalBlock`
- `DebugLexicalBlockDiscriminator`
- `DebugScope`
- `DebugNoScope`
- `DebugInlinedAt`
- `DebugLocalVariable`
- `DebugInlinedVariable`
- `DebugDeclare`
- `DebugValue`
- `DebugOperation`
- `DebugExpression`
- `DebugMacroDef`
- `DebugMacroUndef`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::Decoration

*Enum*

SPIR-V operand kind: [Decoration](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_decoration_a_decoration)

**Variants:**
- `RelaxedPrecision`
- `SpecId`
- `Block`
- `BufferBlock`
- `RowMajor`
- `ColMajor`
- `ArrayStride`
- `MatrixStride`
- `GLSLShared`
- `GLSLPacked`
- `CPacked`
- `BuiltIn`
- `NoPerspective`
- `Flat`
- `Patch`
- `Centroid`
- `Sample`
- `Invariant`
- `Restrict`
- `Aliased`
- `Volatile`
- `Constant`
- `Coherent`
- `NonWritable`
- `NonReadable`
- `Uniform`
- `UniformId`
- `SaturatedConversion`
- `Stream`
- `Location`
- `Component`
- `Index`
- `Binding`
- `DescriptorSet`
- `Offset`
- `XfbBuffer`
- `XfbStride`
- `FuncParamAttr`
- `FPRoundingMode`
- `FPFastMathMode`
- `LinkageAttributes`
- `NoContraction`
- `InputAttachmentIndex`
- `Alignment`
- `MaxByteOffset`
- `AlignmentId`
- `MaxByteOffsetId`
- `SaturatedToLargestFloat8NormalConversionEXT`
- `NoSignedWrap`
- `NoUnsignedWrap`
- `WeightTextureQCOM`
- `BlockMatchTextureQCOM`
- `BlockMatchSamplerQCOM`
- `ExplicitInterpAMD`
- `NodeSharesPayloadLimitsWithAMDX`
- `NodeMaxPayloadsAMDX`
- `TrackFinishWritingAMDX`
- `PayloadNodeNameAMDX`
- `PayloadNodeBaseIndexAMDX`
- `PayloadNodeSparseArrayAMDX`
- `PayloadNodeArraySizeAMDX`
- `PayloadDispatchIndirectAMDX`
- `ArrayStrideIdEXT`
- `OffsetIdEXT`
- `OverrideCoverageNV`
- `PassthroughNV`
- `ViewportRelativeNV`
- `SecondaryViewportRelativeNV`
- `PerPrimitiveEXT`
- `PerViewNV`
- `PerTaskNV`
- `PerVertexKHR`
- `NonUniform`
- `RestrictPointer`
- `AliasedPointer`
- `MemberOffsetNV`
- `HitObjectShaderRecordBufferNV`
- `HitObjectShaderRecordBufferEXT`
- `BankNV`
- `BindlessSamplerNV`
- `BindlessImageNV`
- `BoundSamplerNV`
- `BoundImageNV`
- `SIMTCallINTEL`
- `ReferencedIndirectlyINTEL`
- `ClobberINTEL`
- `SideEffectsINTEL`
- `VectorComputeVariableINTEL`
- `FuncParamIOKindINTEL`
- `VectorComputeFunctionINTEL`
- `StackCallINTEL`
- `GlobalVariableOffsetINTEL`
- `CounterBuffer`
- `UserSemantic`
- `UserTypeGOOGLE`
- `FunctionRoundingModeINTEL`
- `FunctionDenormModeINTEL`
- `RegisterALTERA`
- `MemoryALTERA`
- `NumbanksALTERA`
- `BankwidthALTERA`
- `MaxPrivateCopiesALTERA`
- `SinglepumpALTERA`
- `DoublepumpALTERA`
- `MaxReplicatesALTERA`
- `SimpleDualPortALTERA`
- `MergeALTERA`
- `BankBitsALTERA`
- `ForcePow2DepthALTERA`
- `StridesizeALTERA`
- `WordsizeALTERA`
- `TrueDualPortALTERA`
- `BurstCoalesceALTERA`
- `CacheSizeALTERA`
- `DontStaticallyCoalesceALTERA`
- `PrefetchALTERA`
- `StallEnableALTERA`
- `FuseLoopsInFunctionALTERA`
- `MathOpDSPModeALTERA`
- `AliasScopeINTEL`
- `NoAliasINTEL`
- `InitiationIntervalALTERA`
- `MaxConcurrencyALTERA`
- `PipelineEnableALTERA`
- `BufferLocationALTERA`
- `IOPipeStorageALTERA`
- `FunctionFloatingPointModeINTEL`
- `SingleElementVectorINTEL`
- `VectorComputeCallableFunctionINTEL`
- `MediaBlockIOINTEL`
- `StallFreeALTERA`
- `FPMaxErrorDecorationINTEL`
- `LatencyControlLabelALTERA`
- `LatencyControlConstraintALTERA`
- `ConduitKernelArgumentALTERA`
- `RegisterMapKernelArgumentALTERA`
- `MMHostInterfaceAddressWidthALTERA`
- `MMHostInterfaceDataWidthALTERA`
- `MMHostInterfaceLatencyALTERA`
- `MMHostInterfaceReadWriteModeALTERA`
- `MMHostInterfaceMaxBurstALTERA`
- `MMHostInterfaceWaitRequestALTERA`
- `StableKernelArgumentALTERA`
- `HostAccessINTEL`
- `InitModeALTERA`
- `ImplementInRegisterMapALTERA`
- `ConditionalINTEL`
- `CacheControlLoadINTEL`
- `CacheControlStoreINTEL`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## spirv::Dim

*Enum*

SPIR-V operand kind: [Dim](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_dim_a_dim)

**Variants:**
- `Dim1D`
- `Dim2D`
- `Dim3D`
- `DimCube`
- `DimRect`
- `DimBuffer`
- `DimSubpassData`
- `DimTileImageDataEXT`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::ExecutionMode

*Enum*

SPIR-V operand kind: [ExecutionMode](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_execution_mode_a_execution_mode)

**Variants:**
- `Invocations`
- `SpacingEqual`
- `SpacingFractionalEven`
- `SpacingFractionalOdd`
- `VertexOrderCw`
- `VertexOrderCcw`
- `PixelCenterInteger`
- `OriginUpperLeft`
- `OriginLowerLeft`
- `EarlyFragmentTests`
- `PointMode`
- `Xfb`
- `DepthReplacing`
- `DepthGreater`
- `DepthLess`
- `DepthUnchanged`
- `LocalSize`
- `LocalSizeHint`
- `InputPoints`
- `InputLines`
- `InputLinesAdjacency`
- `Triangles`
- `InputTrianglesAdjacency`
- `Quads`
- `Isolines`
- `OutputVertices`
- `OutputPoints`
- `OutputLineStrip`
- `OutputTriangleStrip`
- `VecTypeHint`
- `ContractionOff`
- `Initializer`
- `Finalizer`
- `SubgroupSize`
- `SubgroupsPerWorkgroup`
- `SubgroupsPerWorkgroupId`
- `LocalSizeId`
- `LocalSizeHintId`
- `NonCoherentColorAttachmentReadEXT`
- `NonCoherentDepthAttachmentReadEXT`
- `NonCoherentStencilAttachmentReadEXT`
- `SubgroupUniformControlFlowKHR`
- `PostDepthCoverage`
- `DenormPreserve`
- `DenormFlushToZero`
- `SignedZeroInfNanPreserve`
- `RoundingModeRTE`
- `RoundingModeRTZ`
- `NonCoherentTileAttachmentReadQCOM`
- `TileShadingRateQCOM`
- `EarlyAndLateFragmentTestsAMD`
- `StencilRefReplacingEXT`
- `CoalescingAMDX`
- `IsApiEntryAMDX`
- `MaxNodeRecursionAMDX`
- `StaticNumWorkgroupsAMDX`
- `ShaderIndexAMDX`
- `MaxNumWorkgroupsAMDX`
- `StencilRefUnchangedFrontAMD`
- `StencilRefGreaterFrontAMD`
- `StencilRefLessFrontAMD`
- `StencilRefUnchangedBackAMD`
- `StencilRefGreaterBackAMD`
- `StencilRefLessBackAMD`
- `QuadDerivativesKHR`
- `RequireFullQuadsKHR`
- `SharesInputWithAMDX`
- `OutputLinesEXT`
- `OutputPrimitivesEXT`
- `DerivativeGroupQuadsKHR`
- `DerivativeGroupLinearKHR`
- `OutputTrianglesEXT`
- `PixelInterlockOrderedEXT`
- `PixelInterlockUnorderedEXT`
- `SampleInterlockOrderedEXT`
- `SampleInterlockUnorderedEXT`
- `ShadingRateInterlockOrderedEXT`
- `ShadingRateInterlockUnorderedEXT`
- `Shader64BitIndexingEXT`
- `SharedLocalMemorySizeINTEL`
- `RoundingModeRTPINTEL`
- `RoundingModeRTNINTEL`
- `FloatingPointModeALTINTEL`
- `FloatingPointModeIEEEINTEL`
- `MaxWorkgroupSizeINTEL`
- `MaxWorkDimINTEL`
- `NoGlobalOffsetINTEL`
- `NumSIMDWorkitemsINTEL`
- `SchedulerTargetFmaxMhzINTEL`
- `MaximallyReconvergesKHR`
- `FPFastMathDefault`
- `StreamingInterfaceINTEL`
- `RegisterMapInterfaceINTEL`
- `NamedBarrierCountINTEL`
- `MaximumRegistersINTEL`
- `MaximumRegistersIdINTEL`
- `NamedMaximumRegistersINTEL`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## spirv::ExecutionModel

*Enum*

SPIR-V operand kind: [ExecutionModel](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_execution_model_a_execution_model)

**Variants:**
- `Vertex`
- `TessellationControl`
- `TessellationEvaluation`
- `Geometry`
- `Fragment`
- `GLCompute`
- `Kernel`
- `TaskNV`
- `MeshNV`
- `RayGenerationKHR`
- `IntersectionKHR`
- `AnyHitKHR`
- `ClosestHitKHR`
- `MissKHR`
- `CallableKHR`
- `TaskEXT`
- `MeshEXT`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## spirv::FPDenormMode

*Enum*

SPIR-V operand kind: [FPDenormMode](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_fp_denorm_mode_a_fp_denorm_mode)

**Variants:**
- `Preserve`
- `FlushToZero`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## spirv::FPEncoding

*Enum*

SPIR-V operand kind: [FPEncoding](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_fp_encoding_a_fp_encoding)

**Variants:**
- `BFloat16KHR`
- `Float8E4M3EXT`
- `Float8E5M2EXT`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## spirv::FPFastMathMode

*Struct*

SPIR-V operand kind: [FPFastMathMode](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_fp_fast_math_mode_a_fp_fast_math_mode)

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<FPFastMathMode>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<FPFastMathMode>` - Yield a set of contained named flags values.

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> FPFastMathMode`
  - `fn all_named() -> FPFastMathMode`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: FPFastMathMode) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## spirv::FPOperationMode

*Enum*

SPIR-V operand kind: [FPOperationMode](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_fp_operation_mode_a_fp_operation_mode)

**Variants:**
- `IEEE`
- `ALT`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## spirv::FPRoundingMode

*Enum*

SPIR-V operand kind: [FPRoundingMode](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_fp_rounding_mode_a_fp_rounding_mode)

**Variants:**
- `RTE`
- `RTZ`
- `RTP`
- `RTN`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## spirv::FragmentShadingRate

*Struct*

SPIR-V operand kind: [FragmentShadingRate](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_fragment_shading_rate_a_fragment_shading_rate)

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<FragmentShadingRate>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<FragmentShadingRate>` - Yield a set of contained named flags values.

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> FragmentShadingRate`
  - `fn all_named() -> FragmentShadingRate`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: FragmentShadingRate) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## spirv::FunctionControl

*Struct*

SPIR-V operand kind: [FunctionControl](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_function_control_a_function_control)

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<FunctionControl>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<FunctionControl>` - Yield a set of contained named flags values.

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: FunctionControl) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> FunctionControl`
  - `fn all_named() -> FunctionControl`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.



## spirv::FunctionParameterAttribute

*Enum*

SPIR-V operand kind: [FunctionParameterAttribute](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_function_parameter_attribute_a_function_parameter_attribute)

**Variants:**
- `Zext`
- `Sext`
- `ByVal`
- `Sret`
- `NoAlias`
- `NoCapture`
- `NoWrite`
- `NoReadWrite`
- `RuntimeAlignedALTERA`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## spirv::GlslStd450Op

*Enum*

[GLSL.std.450](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.glsl.std.450.grammar.json) extended instruction opcode

**Variants:**
- `Round`
- `RoundEven`
- `Trunc`
- `FAbs`
- `SAbs`
- `FSign`
- `SSign`
- `Floor`
- `Ceil`
- `Fract`
- `Radians`
- `Degrees`
- `Sin`
- `Cos`
- `Tan`
- `Asin`
- `Acos`
- `Atan`
- `Sinh`
- `Cosh`
- `Tanh`
- `Asinh`
- `Acosh`
- `Atanh`
- `Atan2`
- `Pow`
- `Exp`
- `Log`
- `Exp2`
- `Log2`
- `Sqrt`
- `InverseSqrt`
- `Determinant`
- `MatrixInverse`
- `Modf`
- `ModfStruct`
- `FMin`
- `UMin`
- `SMin`
- `FMax`
- `UMax`
- `SMax`
- `FClamp`
- `UClamp`
- `SClamp`
- `FMix`
- `IMix`
- `Step`
- `SmoothStep`
- `Fma`
- `Frexp`
- `FrexpStruct`
- `Ldexp`
- `PackSnorm4x8`
- `PackUnorm4x8`
- `PackSnorm2x16`
- `PackUnorm2x16`
- `PackHalf2x16`
- `PackDouble2x32`
- `UnpackSnorm2x16`
- `UnpackUnorm2x16`
- `UnpackHalf2x16`
- `UnpackSnorm4x8`
- `UnpackUnorm4x8`
- `UnpackDouble2x32`
- `Length`
- `Distance`
- `Cross`
- `Normalize`
- `FaceForward`
- `Reflect`
- `Refract`
- `FindILsb`
- `FindSMsb`
- `FindUMsb`
- `InterpolateAtCentroid`
- `InterpolateAtSample`
- `InterpolateAtOffset`
- `NMin`
- `NMax`
- `NClamp`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::GroupOperation

*Enum*

SPIR-V operand kind: [GroupOperation](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_group_operation_a_group_operation)

**Variants:**
- `Reduce`
- `InclusiveScan`
- `ExclusiveScan`
- `ClusteredReduce`
- `PartitionedReduceEXT`
- `PartitionedInclusiveScanEXT`
- `PartitionedExclusiveScanEXT`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::HostAccessQualifier

*Enum*

SPIR-V operand kind: [HostAccessQualifier](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_host_access_qualifier_a_host_access_qualifier)

**Variants:**
- `NoneINTEL`
- `ReadINTEL`
- `WriteINTEL`
- `ReadWriteINTEL`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::ImageChannelDataType

*Enum*

SPIR-V operand kind: [ImageChannelDataType](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_image_channel_data_type_a_image_channel_data_type)

**Variants:**
- `SnormInt8`
- `SnormInt16`
- `UnormInt8`
- `UnormInt16`
- `UnormShort565`
- `UnormShort555`
- `UnormInt101010`
- `SignedInt8`
- `SignedInt16`
- `SignedInt32`
- `UnsignedInt8`
- `UnsignedInt16`
- `UnsignedInt32`
- `HalfFloat`
- `Float`
- `UnormInt24`
- `UnormInt101010_2`
- `UnormInt10X6EXT`
- `UnsignedIntRaw10EXT`
- `UnsignedIntRaw12EXT`
- `UnormInt2_101010EXT`
- `UnsignedInt10X6EXT`
- `UnsignedInt12X4EXT`
- `UnsignedInt14X2EXT`
- `UnormInt12X4EXT`
- `UnormInt14X2EXT`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::ImageChannelOrder

*Enum*

SPIR-V operand kind: [ImageChannelOrder](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_image_channel_order_a_image_channel_order)

**Variants:**
- `R`
- `A`
- `RG`
- `RA`
- `RGB`
- `RGBA`
- `BGRA`
- `ARGB`
- `Intensity`
- `Luminance`
- `Rx`
- `RGx`
- `RGBx`
- `Depth`
- `DepthStencil`
- `sRGB`
- `sRGBx`
- `sRGBA`
- `sBGRA`
- `ABGR`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## spirv::ImageFormat

*Enum*

SPIR-V operand kind: [ImageFormat](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_image_format_a_image_format)

**Variants:**
- `Unknown`
- `Rgba32f`
- `Rgba16f`
- `R32f`
- `Rgba8`
- `Rgba8Snorm`
- `Rg32f`
- `Rg16f`
- `R11fG11fB10f`
- `R16f`
- `Rgba16`
- `Rgb10A2`
- `Rg16`
- `Rg8`
- `R16`
- `R8`
- `Rgba16Snorm`
- `Rg16Snorm`
- `Rg8Snorm`
- `R16Snorm`
- `R8Snorm`
- `Rgba32i`
- `Rgba16i`
- `Rgba8i`
- `R32i`
- `Rg32i`
- `Rg16i`
- `Rg8i`
- `R16i`
- `R8i`
- `Rgba32ui`
- `Rgba16ui`
- `Rgba8ui`
- `R32ui`
- `Rgb10a2ui`
- `Rg32ui`
- `Rg16ui`
- `Rg8ui`
- `R16ui`
- `R8ui`
- `R64ui`
- `R64i`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::ImageOperands

*Struct*

SPIR-V operand kind: [ImageOperands](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_image_operands_a_image_operands)

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<ImageOperands>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<ImageOperands>` - Yield a set of contained named flags values.

**Traits:** PublicFlags, Copy, Eq

**Trait Implementations:**

- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **BitOr**
  - `fn bitor(self: Self, other: ImageOperands) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> ImageOperands`
  - `fn all_named() -> ImageOperands`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.



## spirv::InitializationModeQualifier

*Enum*

SPIR-V operand kind: [InitializationModeQualifier](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_initialization_mode_qualifier_a_initialization_mode_qualifier)

**Variants:**
- `InitOnDeviceReprogramALTERA`
- `InitOnDeviceResetALTERA`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## spirv::KernelEnqueueFlags

*Enum*

SPIR-V operand kind: [KernelEnqueueFlags](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_kernel_enqueue_flags_a_kernel_enqueue_flags)

**Variants:**
- `NoWait`
- `WaitKernel`
- `WaitWorkGroup`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`



## spirv::KernelProfilingInfo

*Struct*

SPIR-V operand kind: [KernelProfilingInfo](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_kernel_profiling_info_a_kernel_profiling_info)

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<KernelProfilingInfo>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<KernelProfilingInfo>` - Yield a set of contained named flags values.

**Traits:** PublicFlags, Copy, Eq

**Trait Implementations:**

- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> KernelProfilingInfo`
  - `fn all_named() -> KernelProfilingInfo`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: KernelProfilingInfo) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).



## spirv::LinkageType

*Enum*

SPIR-V operand kind: [LinkageType](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_linkage_type_a_linkage_type)

**Variants:**
- `Export`
- `Import`
- `LinkOnceODR`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::LoadCacheControl

*Enum*

SPIR-V operand kind: [LoadCacheControl](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_load_cache_control_a_load_cache_control)

**Variants:**
- `UncachedINTEL`
- `CachedINTEL`
- `StreamingINTEL`
- `InvalidateAfterReadINTEL`
- `ConstCachedINTEL`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## spirv::LoopControl

*Struct*

SPIR-V operand kind: [LoopControl](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_loop_control_a_loop_control)

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<LoopControl>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<LoopControl>` - Yield a set of contained named flags values.

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **BitOr**
  - `fn bitor(self: Self, other: LoopControl) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> LoopControl`
  - `fn all_named() -> LoopControl`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`



## spirv::MAGIC_NUMBER

*Constant*: `u32`



## spirv::MAJOR_VERSION

*Constant*: `u8`



## spirv::MINOR_VERSION

*Constant*: `u8`



## spirv::MatrixMultiplyAccumulateOperands

*Struct*

SPIR-V operand kind: [MatrixMultiplyAccumulateOperands](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_matrix_multiply_accumulate_operands_a_matrix_multiply_accumulate_operands)

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<MatrixMultiplyAccumulateOperands>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<MatrixMultiplyAccumulateOperands>` - Yield a set of contained named flags values.

**Traits:** PublicFlags, Copy, Eq

**Trait Implementations:**

- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> MatrixMultiplyAccumulateOperands`
  - `fn all_named() -> MatrixMultiplyAccumulateOperands`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: MatrixMultiplyAccumulateOperands) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).



## spirv::MemoryAccess

*Struct*

SPIR-V operand kind: [MemoryAccess](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_memory_access_a_memory_access)

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<MemoryAccess>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<MemoryAccess>` - Yield a set of contained named flags values.

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> MemoryAccess`
  - `fn all_named() -> MemoryAccess`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: MemoryAccess) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## spirv::MemoryModel

*Enum*

SPIR-V operand kind: [MemoryModel](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_memory_model_a_memory_model)

**Variants:**
- `Simple`
- `GLSL450`
- `OpenCL`
- `Vulkan`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## spirv::MemorySemantics

*Struct*

SPIR-V operand kind: [MemorySemantics](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_memory_semantics_a_memory_semantics)

**Tuple Struct**: `()`

**Methods:**

- `fn iter(self: &Self) -> $crate::iter::Iter<MemorySemantics>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<MemorySemantics>` - Yield a set of contained named flags values.
- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> MemorySemantics`
  - `fn all_named() -> MemorySemantics`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: MemorySemantics) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.



## spirv::NamedMaximumNumberOfRegisters

*Enum*

SPIR-V operand kind: [NamedMaximumNumberOfRegisters](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_named_maximum_number_of_registers_a_named_maximum_number_of_registers)

**Variants:**
- `AutoINTEL`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## spirv::NonsemanticClspvreflectionOp

*Enum*

[NonSemantic.ClspvReflection](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.nonsemantic.clspvreflection.grammar.json) extended instruction opcode

**Variants:**
- `Kernel`
- `ArgumentInfo`
- `ArgumentStorageBuffer`
- `ArgumentUniform`
- `ArgumentPodStorageBuffer`
- `ArgumentPodUniform`
- `ArgumentPodPushConstant`
- `ArgumentSampledImage`
- `ArgumentStorageImage`
- `ArgumentSampler`
- `ArgumentWorkgroup`
- `SpecConstantWorkgroupSize`
- `SpecConstantGlobalOffset`
- `SpecConstantWorkDim`
- `PushConstantGlobalOffset`
- `PushConstantEnqueuedLocalSize`
- `PushConstantGlobalSize`
- `PushConstantRegionOffset`
- `PushConstantNumWorkgroups`
- `PushConstantRegionGroupOffset`
- `ConstantDataStorageBuffer`
- `ConstantDataUniform`
- `LiteralSampler`
- `PropertyRequiredWorkgroupSize`
- `SpecConstantSubgroupMaxSize`
- `ArgumentPointerPushConstant`
- `ArgumentPointerUniform`
- `ProgramScopeVariablesStorageBuffer`
- `ProgramScopeVariablePointerRelocation`
- `ImageArgumentInfoChannelOrderPushConstant`
- `ImageArgumentInfoChannelDataTypePushConstant`
- `ImageArgumentInfoChannelOrderUniform`
- `ImageArgumentInfoChannelDataTypeUniform`
- `ArgumentStorageTexelBuffer`
- `ArgumentUniformTexelBuffer`
- `ConstantDataPointerPushConstant`
- `ProgramScopeVariablePointerPushConstant`
- `PrintfInfo`
- `PrintfBufferStorageBuffer`
- `PrintfBufferPointerPushConstant`
- `NormalizedSamplerMaskPushConstant`
- `WorkgroupVariableSize`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## spirv::NonsemanticDebugbreakOp

*Enum*

[NonSemantic.DebugBreak](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.nonsemantic.debugbreak.grammar.json) extended instruction opcode

**Variants:**
- `DebugBreak`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::NonsemanticDebugprintfOp

*Enum*

[NonSemantic.DebugPrintf](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.nonsemantic.debugprintf.grammar.json) extended instruction opcode

**Variants:**
- `DebugPrintf`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::NonsemanticShaderDebuginfo100Op

*Enum*

[NonSemantic.Shader.DebugInfo.100](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.nonsemantic.shader.debuginfo.100.grammar.json) extended instruction opcode

**Variants:**
- `DebugInfoNone`
- `DebugCompilationUnit`
- `DebugTypeBasic`
- `DebugTypePointer`
- `DebugTypeQualifier`
- `DebugTypeArray`
- `DebugTypeVector`
- `DebugTypedef`
- `DebugTypeFunction`
- `DebugTypeEnum`
- `DebugTypeComposite`
- `DebugTypeMember`
- `DebugTypeInheritance`
- `DebugTypePtrToMember`
- `DebugTypeTemplate`
- `DebugTypeTemplateParameter`
- `DebugTypeTemplateTemplateParameter`
- `DebugTypeTemplateParameterPack`
- `DebugGlobalVariable`
- `DebugFunctionDeclaration`
- `DebugFunction`
- `DebugLexicalBlock`
- `DebugLexicalBlockDiscriminator`
- `DebugScope`
- `DebugNoScope`
- `DebugInlinedAt`
- `DebugLocalVariable`
- `DebugInlinedVariable`
- `DebugDeclare`
- `DebugValue`
- `DebugOperation`
- `DebugExpression`
- `DebugMacroDef`
- `DebugMacroUndef`
- `DebugImportedEntity`
- `DebugSource`
- `DebugFunctionDefinition`
- `DebugSourceContinued`
- `DebugLine`
- `DebugNoLine`
- `DebugBuildIdentifier`
- `DebugStoragePath`
- `DebugEntryPoint`
- `DebugTypeMatrix`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::NonsemanticVkspreflectionOp

*Enum*

[NonSemantic.VkspReflection](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.nonsemantic.vkspreflection.grammar.json) extended instruction opcode

**Variants:**
- `Configuration`
- `StartCounter`
- `StopCounter`
- `PushConstants`
- `SpecializationMapEntry`
- `DescriptorSetBuffer`
- `DescriptorSetImage`
- `DescriptorSetSampler`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::Op

*Enum*

SPIR-V [instructions](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_instructions_a_instructions) opcodes

**Variants:**
- `Nop`
- `Undef`
- `SourceContinued`
- `Source`
- `SourceExtension`
- `Name`
- `MemberName`
- `String`
- `Line`
- `Extension`
- `ExtInstImport`
- `ExtInst`
- `MemoryModel`
- `EntryPoint`
- `ExecutionMode`
- `Capability`
- `TypeVoid`
- `TypeBool`
- `TypeInt`
- `TypeFloat`
- `TypeVector`
- `TypeMatrix`
- `TypeImage`
- `TypeSampler`
- `TypeSampledImage`
- `TypeArray`
- `TypeRuntimeArray`
- `TypeStruct`
- `TypeOpaque`
- `TypePointer`
- `TypeFunction`
- `TypeEvent`
- `TypeDeviceEvent`
- `TypeReserveId`
- `TypeQueue`
- `TypePipe`
- `TypeForwardPointer`
- `ConstantTrue`
- `ConstantFalse`
- `Constant`
- `ConstantComposite`
- `ConstantSampler`
- `ConstantNull`
- `SpecConstantTrue`
- `SpecConstantFalse`
- `SpecConstant`
- `SpecConstantComposite`
- `SpecConstantOp`
- `Function`
- `FunctionParameter`
- `FunctionEnd`
- `FunctionCall`
- `Variable`
- `ImageTexelPointer`
- `Load`
- `Store`
- `CopyMemory`
- `CopyMemorySized`
- `AccessChain`
- `InBoundsAccessChain`
- `PtrAccessChain`
- `ArrayLength`
- `GenericPtrMemSemantics`
- `InBoundsPtrAccessChain`
- `Decorate`
- `MemberDecorate`
- `DecorationGroup`
- `GroupDecorate`
- `GroupMemberDecorate`
- `VectorExtractDynamic`
- `VectorInsertDynamic`
- `VectorShuffle`
- `CompositeConstruct`
- `CompositeExtract`
- `CompositeInsert`
- `CopyObject`
- `Transpose`
- `SampledImage`
- `ImageSampleImplicitLod`
- `ImageSampleExplicitLod`
- `ImageSampleDrefImplicitLod`
- `ImageSampleDrefExplicitLod`
- `ImageSampleProjImplicitLod`
- `ImageSampleProjExplicitLod`
- `ImageSampleProjDrefImplicitLod`
- `ImageSampleProjDrefExplicitLod`
- `ImageFetch`
- `ImageGather`
- `ImageDrefGather`
- `ImageRead`
- `ImageWrite`
- `Image`
- `ImageQueryFormat`
- `ImageQueryOrder`
- `ImageQuerySizeLod`
- `ImageQuerySize`
- `ImageQueryLod`
- `ImageQueryLevels`
- `ImageQuerySamples`
- `ConvertFToU`
- `ConvertFToS`
- `ConvertSToF`
- `ConvertUToF`
- `UConvert`
- `SConvert`
- `FConvert`
- `QuantizeToF16`
- `ConvertPtrToU`
- `SatConvertSToU`
- `SatConvertUToS`
- `ConvertUToPtr`
- `PtrCastToGeneric`
- `GenericCastToPtr`
- `GenericCastToPtrExplicit`
- `Bitcast`
- `SNegate`
- `FNegate`
- `IAdd`
- `FAdd`
- `ISub`
- `FSub`
- `IMul`
- `FMul`
- `UDiv`
- `SDiv`
- `FDiv`
- `UMod`
- `SRem`
- `SMod`
- `FRem`
- `FMod`
- `VectorTimesScalar`
- `MatrixTimesScalar`
- `VectorTimesMatrix`
- `MatrixTimesVector`
- `MatrixTimesMatrix`
- `OuterProduct`
- `Dot`
- `IAddCarry`
- `ISubBorrow`
- `UMulExtended`
- `SMulExtended`
- `Any`
- `All`
- `IsNan`
- `IsInf`
- `IsFinite`
- `IsNormal`
- `SignBitSet`
- `LessOrGreater`
- `Ordered`
- `Unordered`
- `LogicalEqual`
- `LogicalNotEqual`
- `LogicalOr`
- `LogicalAnd`
- `LogicalNot`
- `Select`
- `IEqual`
- `INotEqual`
- `UGreaterThan`
- `SGreaterThan`
- `UGreaterThanEqual`
- `SGreaterThanEqual`
- `ULessThan`
- `SLessThan`
- `ULessThanEqual`
- `SLessThanEqual`
- `FOrdEqual`
- `FUnordEqual`
- `FOrdNotEqual`
- `FUnordNotEqual`
- `FOrdLessThan`
- `FUnordLessThan`
- `FOrdGreaterThan`
- `FUnordGreaterThan`
- `FOrdLessThanEqual`
- `FUnordLessThanEqual`
- `FOrdGreaterThanEqual`
- `FUnordGreaterThanEqual`
- `ShiftRightLogical`
- `ShiftRightArithmetic`
- `ShiftLeftLogical`
- `BitwiseOr`
- `BitwiseXor`
- `BitwiseAnd`
- `Not`
- `BitFieldInsert`
- `BitFieldSExtract`
- `BitFieldUExtract`
- `BitReverse`
- `BitCount`
- `DPdx`
- `DPdy`
- `Fwidth`
- `DPdxFine`
- `DPdyFine`
- `FwidthFine`
- `DPdxCoarse`
- `DPdyCoarse`
- `FwidthCoarse`
- `EmitVertex`
- `EndPrimitive`
- `EmitStreamVertex`
- `EndStreamPrimitive`
- `ControlBarrier`
- `MemoryBarrier`
- `AtomicLoad`
- `AtomicStore`
- `AtomicExchange`
- `AtomicCompareExchange`
- `AtomicCompareExchangeWeak`
- `AtomicIIncrement`
- `AtomicIDecrement`
- `AtomicIAdd`
- `AtomicISub`
- `AtomicSMin`
- `AtomicUMin`
- `AtomicSMax`
- `AtomicUMax`
- `AtomicAnd`
- `AtomicOr`
- `AtomicXor`
- `Phi`
- `LoopMerge`
- `SelectionMerge`
- `Label`
- `Branch`
- `BranchConditional`
- `Switch`
- `Kill`
- `Return`
- `ReturnValue`
- `Unreachable`
- `LifetimeStart`
- `LifetimeStop`
- `GroupAsyncCopy`
- `GroupWaitEvents`
- `GroupAll`
- `GroupAny`
- `GroupBroadcast`
- `GroupIAdd`
- `GroupFAdd`
- `GroupFMin`
- `GroupUMin`
- `GroupSMin`
- `GroupFMax`
- `GroupUMax`
- `GroupSMax`
- `ReadPipe`
- `WritePipe`
- `ReservedReadPipe`
- `ReservedWritePipe`
- `ReserveReadPipePackets`
- `ReserveWritePipePackets`
- `CommitReadPipe`
- `CommitWritePipe`
- `IsValidReserveId`
- `GetNumPipePackets`
- `GetMaxPipePackets`
- `GroupReserveReadPipePackets`
- `GroupReserveWritePipePackets`
- `GroupCommitReadPipe`
- `GroupCommitWritePipe`
- `EnqueueMarker`
- `EnqueueKernel`
- `GetKernelNDrangeSubGroupCount`
- `GetKernelNDrangeMaxSubGroupSize`
- `GetKernelWorkGroupSize`
- `GetKernelPreferredWorkGroupSizeMultiple`
- `RetainEvent`
- `ReleaseEvent`
- `CreateUserEvent`
- `IsValidEvent`
- `SetUserEventStatus`
- `CaptureEventProfilingInfo`
- `GetDefaultQueue`
- `BuildNDRange`
- `ImageSparseSampleImplicitLod`
- `ImageSparseSampleExplicitLod`
- `ImageSparseSampleDrefImplicitLod`
- `ImageSparseSampleDrefExplicitLod`
- `ImageSparseSampleProjImplicitLod`
- `ImageSparseSampleProjExplicitLod`
- `ImageSparseSampleProjDrefImplicitLod`
- `ImageSparseSampleProjDrefExplicitLod`
- `ImageSparseFetch`
- `ImageSparseGather`
- `ImageSparseDrefGather`
- `ImageSparseTexelsResident`
- `NoLine`
- `AtomicFlagTestAndSet`
- `AtomicFlagClear`
- `ImageSparseRead`
- `SizeOf`
- `TypePipeStorage`
- `ConstantPipeStorage`
- `CreatePipeFromPipeStorage`
- `GetKernelLocalSizeForSubgroupCount`
- `GetKernelMaxNumSubgroups`
- `TypeNamedBarrier`
- `NamedBarrierInitialize`
- `MemoryNamedBarrier`
- `ModuleProcessed`
- `ExecutionModeId`
- `DecorateId`
- `GroupNonUniformElect`
- `GroupNonUniformAll`
- `GroupNonUniformAny`
- `GroupNonUniformAllEqual`
- `GroupNonUniformBroadcast`
- `GroupNonUniformBroadcastFirst`
- `GroupNonUniformBallot`
- `GroupNonUniformInverseBallot`
- `GroupNonUniformBallotBitExtract`
- `GroupNonUniformBallotBitCount`
- `GroupNonUniformBallotFindLSB`
- `GroupNonUniformBallotFindMSB`
- `GroupNonUniformShuffle`
- `GroupNonUniformShuffleXor`
- `GroupNonUniformShuffleUp`
- `GroupNonUniformShuffleDown`
- `GroupNonUniformIAdd`
- `GroupNonUniformFAdd`
- `GroupNonUniformIMul`
- `GroupNonUniformFMul`
- `GroupNonUniformSMin`
- `GroupNonUniformUMin`
- `GroupNonUniformFMin`
- `GroupNonUniformSMax`
- `GroupNonUniformUMax`
- `GroupNonUniformFMax`
- `GroupNonUniformBitwiseAnd`
- `GroupNonUniformBitwiseOr`
- `GroupNonUniformBitwiseXor`
- `GroupNonUniformLogicalAnd`
- `GroupNonUniformLogicalOr`
- `GroupNonUniformLogicalXor`
- `GroupNonUniformQuadBroadcast`
- `GroupNonUniformQuadSwap`
- `CopyLogical`
- `PtrEqual`
- `PtrNotEqual`
- `PtrDiff`
- `ColorAttachmentReadEXT`
- `DepthAttachmentReadEXT`
- `StencilAttachmentReadEXT`
- `TypeTensorARM`
- `TensorReadARM`
- `TensorWriteARM`
- `TensorQuerySizeARM`
- `GraphConstantARM`
- `GraphEntryPointARM`
- `GraphARM`
- `GraphInputARM`
- `GraphSetOutputARM`
- `GraphEndARM`
- `TypeGraphARM`
- `TerminateInvocation`
- `TypeUntypedPointerKHR`
- `UntypedVariableKHR`
- `UntypedAccessChainKHR`
- `UntypedInBoundsAccessChainKHR`
- `SubgroupBallotKHR`
- `SubgroupFirstInvocationKHR`
- `UntypedPtrAccessChainKHR`
- `UntypedInBoundsPtrAccessChainKHR`
- `UntypedArrayLengthKHR`
- `UntypedPrefetchKHR`
- `FmaKHR`
- `SubgroupAllKHR`
- `SubgroupAnyKHR`
- `SubgroupAllEqualKHR`
- `GroupNonUniformRotateKHR`
- `SubgroupReadInvocationKHR`
- `ExtInstWithForwardRefsKHR`
- `UntypedGroupAsyncCopyKHR`
- `TraceRayKHR`
- `ExecuteCallableKHR`
- `ConvertUToAccelerationStructureKHR`
- `IgnoreIntersectionKHR`
- `TerminateRayKHR`
- `SDot`
- `UDot`
- `SUDot`
- `SDotAccSat`
- `UDotAccSat`
- `SUDotAccSat`
- `TypeCooperativeMatrixKHR`
- `CooperativeMatrixLoadKHR`
- `CooperativeMatrixStoreKHR`
- `CooperativeMatrixMulAddKHR`
- `CooperativeMatrixLengthKHR`
- `ConstantCompositeReplicateEXT`
- `SpecConstantCompositeReplicateEXT`
- `CompositeConstructReplicateEXT`
- `TypeRayQueryKHR`
- `RayQueryInitializeKHR`
- `RayQueryTerminateKHR`
- `RayQueryGenerateIntersectionKHR`
- `RayQueryConfirmIntersectionKHR`
- `RayQueryProceedKHR`
- `RayQueryGetIntersectionTypeKHR`
- `ImageSampleWeightedQCOM`
- `ImageBoxFilterQCOM`
- `ImageBlockMatchSSDQCOM`
- `ImageBlockMatchSADQCOM`
- `BitCastArrayQCOM`
- `ImageBlockMatchWindowSSDQCOM`
- `ImageBlockMatchWindowSADQCOM`
- `ImageBlockMatchGatherSSDQCOM`
- `ImageBlockMatchGatherSADQCOM`
- `CompositeConstructCoopMatQCOM`
- `CompositeExtractCoopMatQCOM`
- `ExtractSubArrayQCOM`
- `GroupIAddNonUniformAMD`
- `GroupFAddNonUniformAMD`
- `GroupFMinNonUniformAMD`
- `GroupUMinNonUniformAMD`
- `GroupSMinNonUniformAMD`
- `GroupFMaxNonUniformAMD`
- `GroupUMaxNonUniformAMD`
- `GroupSMaxNonUniformAMD`
- `FragmentMaskFetchAMD`
- `FragmentFetchAMD`
- `ReadClockKHR`
- `AllocateNodePayloadsAMDX`
- `EnqueueNodePayloadsAMDX`
- `TypeNodePayloadArrayAMDX`
- `FinishWritingNodePayloadAMDX`
- `NodePayloadArrayLengthAMDX`
- `IsNodePayloadValidAMDX`
- `ConstantStringAMDX`
- `SpecConstantStringAMDX`
- `GroupNonUniformQuadAllKHR`
- `GroupNonUniformQuadAnyKHR`
- `TypeBufferEXT`
- `BufferPointerEXT`
- `UntypedImageTexelPointerEXT`
- `MemberDecorateIdEXT`
- `ConstantSizeOfEXT`
- `HitObjectRecordHitMotionNV`
- `HitObjectRecordHitWithIndexMotionNV`
- `HitObjectRecordMissMotionNV`
- `HitObjectGetWorldToObjectNV`
- `HitObjectGetObjectToWorldNV`
- `HitObjectGetObjectRayDirectionNV`
- `HitObjectGetObjectRayOriginNV`
- `HitObjectTraceRayMotionNV`
- `HitObjectGetShaderRecordBufferHandleNV`
- `HitObjectGetShaderBindingTableRecordIndexNV`
- `HitObjectRecordEmptyNV`
- `HitObjectTraceRayNV`
- `HitObjectRecordHitNV`
- `HitObjectRecordHitWithIndexNV`
- `HitObjectRecordMissNV`
- `HitObjectExecuteShaderNV`
- `HitObjectGetCurrentTimeNV`
- `HitObjectGetAttributesNV`
- `HitObjectGetHitKindNV`
- `HitObjectGetPrimitiveIndexNV`
- `HitObjectGetGeometryIndexNV`
- `HitObjectGetInstanceIdNV`
- `HitObjectGetInstanceCustomIndexNV`
- `HitObjectGetWorldRayDirectionNV`
- `HitObjectGetWorldRayOriginNV`
- `HitObjectGetRayTMaxNV`
- `HitObjectGetRayTMinNV`
- `HitObjectIsEmptyNV`
- `HitObjectIsHitNV`
- `HitObjectIsMissNV`
- `ReorderThreadWithHitObjectNV`
- `ReorderThreadWithHintNV`
- `TypeHitObjectNV`
- `ImageSampleFootprintNV`
- `TypeVectorIdEXT`
- `CooperativeVectorMatrixMulNV`
- `CooperativeVectorOuterProductAccumulateNV`
- `CooperativeVectorReduceSumAccumulateNV`
- `CooperativeVectorMatrixMulAddNV`
- `CooperativeMatrixConvertNV`
- `EmitMeshTasksEXT`
- `SetMeshOutputsEXT`
- `GroupNonUniformPartitionEXT`
- `WritePackedPrimitiveIndices4x8NV`
- `FetchMicroTriangleVertexPositionNV`
- `FetchMicroTriangleVertexBarycentricNV`
- `CooperativeVectorLoadNV`
- `CooperativeVectorStoreNV`
- `HitObjectRecordFromQueryEXT`
- `HitObjectRecordMissEXT`
- `HitObjectRecordMissMotionEXT`
- `HitObjectGetIntersectionTriangleVertexPositionsEXT`
- `HitObjectGetRayFlagsEXT`
- `HitObjectSetShaderBindingTableRecordIndexEXT`
- `HitObjectReorderExecuteShaderEXT`
- `HitObjectTraceReorderExecuteEXT`
- `HitObjectTraceMotionReorderExecuteEXT`
- `TypeHitObjectEXT`
- `ReorderThreadWithHintEXT`
- `ReorderThreadWithHitObjectEXT`
- `HitObjectTraceRayEXT`
- `HitObjectTraceRayMotionEXT`
- `HitObjectRecordEmptyEXT`
- `HitObjectExecuteShaderEXT`
- `HitObjectGetCurrentTimeEXT`
- `HitObjectGetAttributesEXT`
- `HitObjectGetHitKindEXT`
- `HitObjectGetPrimitiveIndexEXT`
- `HitObjectGetGeometryIndexEXT`
- `HitObjectGetInstanceIdEXT`
- `HitObjectGetInstanceCustomIndexEXT`
- `HitObjectGetObjectRayOriginEXT`
- `HitObjectGetObjectRayDirectionEXT`
- `HitObjectGetWorldRayDirectionEXT`
- `HitObjectGetWorldRayOriginEXT`
- `HitObjectGetObjectToWorldEXT`
- `HitObjectGetWorldToObjectEXT`
- `HitObjectGetRayTMaxEXT`
- `ReportIntersectionKHR`
- `IgnoreIntersectionNV`
- `TerminateRayNV`
- `TraceNV`
- `TraceMotionNV`
- `TraceRayMotionNV`
- `RayQueryGetIntersectionTriangleVertexPositionsKHR`
- `TypeAccelerationStructureKHR`
- `ExecuteCallableNV`
- `RayQueryGetIntersectionClusterIdNV`
- `HitObjectGetClusterIdNV`
- `HitObjectGetRayTMinEXT`
- `HitObjectGetShaderBindingTableRecordIndexEXT`
- `HitObjectGetShaderRecordBufferHandleEXT`
- `HitObjectIsEmptyEXT`
- `HitObjectIsHitEXT`
- `HitObjectIsMissEXT`
- `TypeCooperativeMatrixNV`
- `CooperativeMatrixLoadNV`
- `CooperativeMatrixStoreNV`
- `CooperativeMatrixMulAddNV`
- `CooperativeMatrixLengthNV`
- `BeginInvocationInterlockEXT`
- `EndInvocationInterlockEXT`
- `CooperativeMatrixReduceNV`
- `CooperativeMatrixLoadTensorNV`
- `CooperativeMatrixStoreTensorNV`
- `CooperativeMatrixPerElementOpNV`
- `TypeTensorLayoutNV`
- `TypeTensorViewNV`
- `CreateTensorLayoutNV`
- `TensorLayoutSetDimensionNV`
- `TensorLayoutSetStrideNV`
- `TensorLayoutSliceNV`
- `TensorLayoutSetClampValueNV`
- `CreateTensorViewNV`
- `TensorViewSetDimensionNV`
- `TensorViewSetStrideNV`
- `DemoteToHelperInvocation`
- `IsHelperInvocationEXT`
- `TensorViewSetClipNV`
- `TensorLayoutSetBlockSizeNV`
- `CooperativeMatrixTransposeNV`
- `ConvertUToImageNV`
- `ConvertUToSamplerNV`
- `ConvertImageToUNV`
- `ConvertSamplerToUNV`
- `ConvertUToSampledImageNV`
- `ConvertSampledImageToUNV`
- `SamplerImageAddressingModeNV`
- `RawAccessChainNV`
- `RayQueryGetIntersectionSpherePositionNV`
- `RayQueryGetIntersectionSphereRadiusNV`
- `RayQueryGetIntersectionLSSPositionsNV`
- `RayQueryGetIntersectionLSSRadiiNV`
- `RayQueryGetIntersectionLSSHitValueNV`
- `HitObjectGetSpherePositionNV`
- `HitObjectGetSphereRadiusNV`
- `HitObjectGetLSSPositionsNV`
- `HitObjectGetLSSRadiiNV`
- `HitObjectIsSphereHitNV`
- `HitObjectIsLSSHitNV`
- `RayQueryIsSphereHitNV`
- `RayQueryIsLSSHitNV`
- `SubgroupShuffleINTEL`
- `SubgroupShuffleDownINTEL`
- `SubgroupShuffleUpINTEL`
- `SubgroupShuffleXorINTEL`
- `SubgroupBlockReadINTEL`
- `SubgroupBlockWriteINTEL`
- `SubgroupImageBlockReadINTEL`
- `SubgroupImageBlockWriteINTEL`
- `SubgroupImageMediaBlockReadINTEL`
- `SubgroupImageMediaBlockWriteINTEL`
- `UCountLeadingZerosINTEL`
- `UCountTrailingZerosINTEL`
- `AbsISubINTEL`
- `AbsUSubINTEL`
- `IAddSatINTEL`
- `UAddSatINTEL`
- `IAverageINTEL`
- `UAverageINTEL`
- `IAverageRoundedINTEL`
- `UAverageRoundedINTEL`
- `ISubSatINTEL`
- `USubSatINTEL`
- `IMul32x16INTEL`
- `UMul32x16INTEL`
- `ConstantFunctionPointerINTEL`
- `FunctionPointerCallINTEL`
- `AsmTargetINTEL`
- `AsmINTEL`
- `AsmCallINTEL`
- `AtomicFMinEXT`
- `AtomicFMaxEXT`
- `AssumeTrueKHR`
- `ExpectKHR`
- `DecorateString`
- `MemberDecorateString`
- `VmeImageINTEL`
- `TypeVmeImageINTEL`
- `TypeAvcImePayloadINTEL`
- `TypeAvcRefPayloadINTEL`
- `TypeAvcSicPayloadINTEL`
- `TypeAvcMcePayloadINTEL`
- `TypeAvcMceResultINTEL`
- `TypeAvcImeResultINTEL`
- `TypeAvcImeResultSingleReferenceStreamoutINTEL`
- `TypeAvcImeResultDualReferenceStreamoutINTEL`
- `TypeAvcImeSingleReferenceStreaminINTEL`
- `TypeAvcImeDualReferenceStreaminINTEL`
- `TypeAvcRefResultINTEL`
- `TypeAvcSicResultINTEL`
- `SubgroupAvcMceGetDefaultInterBaseMultiReferencePenaltyINTEL`
- `SubgroupAvcMceSetInterBaseMultiReferencePenaltyINTEL`
- `SubgroupAvcMceGetDefaultInterShapePenaltyINTEL`
- `SubgroupAvcMceSetInterShapePenaltyINTEL`
- `SubgroupAvcMceGetDefaultInterDirectionPenaltyINTEL`
- `SubgroupAvcMceSetInterDirectionPenaltyINTEL`
- `SubgroupAvcMceGetDefaultIntraLumaShapePenaltyINTEL`
- `SubgroupAvcMceGetDefaultInterMotionVectorCostTableINTEL`
- `SubgroupAvcMceGetDefaultHighPenaltyCostTableINTEL`
- `SubgroupAvcMceGetDefaultMediumPenaltyCostTableINTEL`
- `SubgroupAvcMceGetDefaultLowPenaltyCostTableINTEL`
- `SubgroupAvcMceSetMotionVectorCostFunctionINTEL`
- `SubgroupAvcMceGetDefaultIntraLumaModePenaltyINTEL`
- `SubgroupAvcMceGetDefaultNonDcLumaIntraPenaltyINTEL`
- `SubgroupAvcMceGetDefaultIntraChromaModeBasePenaltyINTEL`
- `SubgroupAvcMceSetAcOnlyHaarINTEL`
- `SubgroupAvcMceSetSourceInterlacedFieldPolarityINTEL`
- `SubgroupAvcMceSetSingleReferenceInterlacedFieldPolarityINTEL`
- `SubgroupAvcMceSetDualReferenceInterlacedFieldPolaritiesINTEL`
- `SubgroupAvcMceConvertToImePayloadINTEL`
- `SubgroupAvcMceConvertToImeResultINTEL`
- `SubgroupAvcMceConvertToRefPayloadINTEL`
- `SubgroupAvcMceConvertToRefResultINTEL`
- `SubgroupAvcMceConvertToSicPayloadINTEL`
- `SubgroupAvcMceConvertToSicResultINTEL`
- `SubgroupAvcMceGetMotionVectorsINTEL`
- `SubgroupAvcMceGetInterDistortionsINTEL`
- `SubgroupAvcMceGetBestInterDistortionsINTEL`
- `SubgroupAvcMceGetInterMajorShapeINTEL`
- `SubgroupAvcMceGetInterMinorShapeINTEL`
- `SubgroupAvcMceGetInterDirectionsINTEL`
- `SubgroupAvcMceGetInterMotionVectorCountINTEL`
- `SubgroupAvcMceGetInterReferenceIdsINTEL`
- `SubgroupAvcMceGetInterReferenceInterlacedFieldPolaritiesINTEL`
- `SubgroupAvcImeInitializeINTEL`
- `SubgroupAvcImeSetSingleReferenceINTEL`
- `SubgroupAvcImeSetDualReferenceINTEL`
- `SubgroupAvcImeRefWindowSizeINTEL`
- `SubgroupAvcImeAdjustRefOffsetINTEL`
- `SubgroupAvcImeConvertToMcePayloadINTEL`
- `SubgroupAvcImeSetMaxMotionVectorCountINTEL`
- `SubgroupAvcImeSetUnidirectionalMixDisableINTEL`
- `SubgroupAvcImeSetEarlySearchTerminationThresholdINTEL`
- `SubgroupAvcImeSetWeightedSadINTEL`
- `SubgroupAvcImeEvaluateWithSingleReferenceINTEL`
- `SubgroupAvcImeEvaluateWithDualReferenceINTEL`
- `SubgroupAvcImeEvaluateWithSingleReferenceStreaminINTEL`
- `SubgroupAvcImeEvaluateWithDualReferenceStreaminINTEL`
- `SubgroupAvcImeEvaluateWithSingleReferenceStreamoutINTEL`
- `SubgroupAvcImeEvaluateWithDualReferenceStreamoutINTEL`
- `SubgroupAvcImeEvaluateWithSingleReferenceStreaminoutINTEL`
- `SubgroupAvcImeEvaluateWithDualReferenceStreaminoutINTEL`
- `SubgroupAvcImeConvertToMceResultINTEL`
- `SubgroupAvcImeGetSingleReferenceStreaminINTEL`
- `SubgroupAvcImeGetDualReferenceStreaminINTEL`
- `SubgroupAvcImeStripSingleReferenceStreamoutINTEL`
- `SubgroupAvcImeStripDualReferenceStreamoutINTEL`
- `SubgroupAvcImeGetStreamoutSingleReferenceMajorShapeMotionVectorsINTEL`
- `SubgroupAvcImeGetStreamoutSingleReferenceMajorShapeDistortionsINTEL`
- `SubgroupAvcImeGetStreamoutSingleReferenceMajorShapeReferenceIdsINTEL`
- `SubgroupAvcImeGetStreamoutDualReferenceMajorShapeMotionVectorsINTEL`
- `SubgroupAvcImeGetStreamoutDualReferenceMajorShapeDistortionsINTEL`
- `SubgroupAvcImeGetStreamoutDualReferenceMajorShapeReferenceIdsINTEL`
- `SubgroupAvcImeGetBorderReachedINTEL`
- `SubgroupAvcImeGetTruncatedSearchIndicationINTEL`
- `SubgroupAvcImeGetUnidirectionalEarlySearchTerminationINTEL`
- `SubgroupAvcImeGetWeightingPatternMinimumMotionVectorINTEL`
- `SubgroupAvcImeGetWeightingPatternMinimumDistortionINTEL`
- `SubgroupAvcFmeInitializeINTEL`
- `SubgroupAvcBmeInitializeINTEL`
- `SubgroupAvcRefConvertToMcePayloadINTEL`
- `SubgroupAvcRefSetBidirectionalMixDisableINTEL`
- `SubgroupAvcRefSetBilinearFilterEnableINTEL`
- `SubgroupAvcRefEvaluateWithSingleReferenceINTEL`
- `SubgroupAvcRefEvaluateWithDualReferenceINTEL`
- `SubgroupAvcRefEvaluateWithMultiReferenceINTEL`
- `SubgroupAvcRefEvaluateWithMultiReferenceInterlacedINTEL`
- `SubgroupAvcRefConvertToMceResultINTEL`
- `SubgroupAvcSicInitializeINTEL`
- `SubgroupAvcSicConfigureSkcINTEL`
- `SubgroupAvcSicConfigureIpeLumaINTEL`
- `SubgroupAvcSicConfigureIpeLumaChromaINTEL`
- `SubgroupAvcSicGetMotionVectorMaskINTEL`
- `SubgroupAvcSicConvertToMcePayloadINTEL`
- `SubgroupAvcSicSetIntraLumaShapePenaltyINTEL`
- `SubgroupAvcSicSetIntraLumaModeCostFunctionINTEL`
- `SubgroupAvcSicSetIntraChromaModeCostFunctionINTEL`
- `SubgroupAvcSicSetBilinearFilterEnableINTEL`
- `SubgroupAvcSicSetSkcForwardTransformEnableINTEL`
- `SubgroupAvcSicSetBlockBasedRawSkipSadINTEL`
- `SubgroupAvcSicEvaluateIpeINTEL`
- `SubgroupAvcSicEvaluateWithSingleReferenceINTEL`
- `SubgroupAvcSicEvaluateWithDualReferenceINTEL`
- `SubgroupAvcSicEvaluateWithMultiReferenceINTEL`
- `SubgroupAvcSicEvaluateWithMultiReferenceInterlacedINTEL`
- `SubgroupAvcSicConvertToMceResultINTEL`
- `SubgroupAvcSicGetIpeLumaShapeINTEL`
- `SubgroupAvcSicGetBestIpeLumaDistortionINTEL`
- `SubgroupAvcSicGetBestIpeChromaDistortionINTEL`
- `SubgroupAvcSicGetPackedIpeLumaModesINTEL`
- `SubgroupAvcSicGetIpeChromaModeINTEL`
- `SubgroupAvcSicGetPackedSkcLumaCountThresholdINTEL`
- `SubgroupAvcSicGetPackedSkcLumaSumThresholdINTEL`
- `SubgroupAvcSicGetInterRawSadsINTEL`
- `VariableLengthArrayINTEL`
- `SaveMemoryINTEL`
- `RestoreMemoryINTEL`
- `ArbitraryFloatSinCosPiALTERA`
- `ArbitraryFloatCastALTERA`
- `ArbitraryFloatCastFromIntALTERA`
- `ArbitraryFloatCastToIntALTERA`
- `ArbitraryFloatAddALTERA`
- `ArbitraryFloatSubALTERA`
- `ArbitraryFloatMulALTERA`
- `ArbitraryFloatDivALTERA`
- `ArbitraryFloatGTALTERA`
- `ArbitraryFloatGEALTERA`
- `ArbitraryFloatLTALTERA`
- `ArbitraryFloatLEALTERA`
- `ArbitraryFloatEQALTERA`
- `ArbitraryFloatRecipALTERA`
- `ArbitraryFloatRSqrtALTERA`
- `ArbitraryFloatCbrtALTERA`
- `ArbitraryFloatHypotALTERA`
- `ArbitraryFloatSqrtALTERA`
- `ArbitraryFloatLogINTEL`
- `ArbitraryFloatLog2INTEL`
- `ArbitraryFloatLog10INTEL`
- `ArbitraryFloatLog1pINTEL`
- `ArbitraryFloatExpINTEL`
- `ArbitraryFloatExp2INTEL`
- `ArbitraryFloatExp10INTEL`
- `ArbitraryFloatExpm1INTEL`
- `ArbitraryFloatSinINTEL`
- `ArbitraryFloatCosINTEL`
- `ArbitraryFloatSinCosINTEL`
- `ArbitraryFloatSinPiINTEL`
- `ArbitraryFloatCosPiINTEL`
- `ArbitraryFloatASinINTEL`
- `ArbitraryFloatASinPiINTEL`
- `ArbitraryFloatACosINTEL`
- `ArbitraryFloatACosPiINTEL`
- `ArbitraryFloatATanINTEL`
- `ArbitraryFloatATanPiINTEL`
- `ArbitraryFloatATan2INTEL`
- `ArbitraryFloatPowINTEL`
- `ArbitraryFloatPowRINTEL`
- `ArbitraryFloatPowNINTEL`
- `LoopControlINTEL`
- `AliasDomainDeclINTEL`
- `AliasScopeDeclINTEL`
- `AliasScopeListDeclINTEL`
- `FixedSqrtALTERA`
- `FixedRecipALTERA`
- `FixedRsqrtALTERA`
- `FixedSinALTERA`
- `FixedCosALTERA`
- `FixedSinCosALTERA`
- `FixedSinPiALTERA`
- `FixedCosPiALTERA`
- `FixedSinCosPiALTERA`
- `FixedLogALTERA`
- `FixedExpALTERA`
- `PtrCastToCrossWorkgroupALTERA`
- `CrossWorkgroupCastToPtrALTERA`
- `ReadPipeBlockingALTERA`
- `WritePipeBlockingALTERA`
- `FPGARegALTERA`
- `RayQueryGetRayTMinKHR`
- `RayQueryGetRayFlagsKHR`
- `RayQueryGetIntersectionTKHR`
- `RayQueryGetIntersectionInstanceCustomIndexKHR`
- `RayQueryGetIntersectionInstanceIdKHR`
- `RayQueryGetIntersectionInstanceShaderBindingTableRecordOffsetKHR`
- `RayQueryGetIntersectionGeometryIndexKHR`
- `RayQueryGetIntersectionPrimitiveIndexKHR`
- `RayQueryGetIntersectionBarycentricsKHR`
- `RayQueryGetIntersectionFrontFaceKHR`
- `RayQueryGetIntersectionCandidateAABBOpaqueKHR`
- `RayQueryGetIntersectionObjectRayDirectionKHR`
- `RayQueryGetIntersectionObjectRayOriginKHR`
- `RayQueryGetWorldRayDirectionKHR`
- `RayQueryGetWorldRayOriginKHR`
- `RayQueryGetIntersectionObjectToWorldKHR`
- `RayQueryGetIntersectionWorldToObjectKHR`
- `AtomicFAddEXT`
- `TypeBufferSurfaceINTEL`
- `TypeStructContinuedINTEL`
- `ConstantCompositeContinuedINTEL`
- `SpecConstantCompositeContinuedINTEL`
- `CompositeConstructContinuedINTEL`
- `ConvertFToBF16INTEL`
- `ConvertBF16ToFINTEL`
- `ControlBarrierArriveINTEL`
- `ControlBarrierWaitINTEL`
- `ArithmeticFenceEXT`
- `TaskSequenceCreateALTERA`
- `TaskSequenceAsyncALTERA`
- `TaskSequenceGetALTERA`
- `TaskSequenceReleaseALTERA`
- `TypeTaskSequenceALTERA`
- `SubgroupBlockPrefetchINTEL`
- `Subgroup2DBlockLoadINTEL`
- `Subgroup2DBlockLoadTransformINTEL`
- `Subgroup2DBlockLoadTransposeINTEL`
- `Subgroup2DBlockPrefetchINTEL`
- `Subgroup2DBlockStoreINTEL`
- `SubgroupMatrixMultiplyAccumulateINTEL`
- `BitwiseFunctionINTEL`
- `UntypedVariableLengthArrayINTEL`
- `ConditionalExtensionINTEL`
- `ConditionalEntryPointINTEL`
- `ConditionalCapabilityINTEL`
- `SpecConstantTargetINTEL`
- `SpecConstantArchitectureINTEL`
- `SpecConstantCapabilitiesINTEL`
- `ConditionalCopyObjectINTEL`
- `GroupIMulKHR`
- `GroupFMulKHR`
- `GroupBitwiseAndKHR`
- `GroupBitwiseOrKHR`
- `GroupBitwiseXorKHR`
- `GroupLogicalAndKHR`
- `GroupLogicalOrKHR`
- `GroupLogicalXorKHR`
- `RoundFToTF32INTEL`
- `MaskedGatherINTEL`
- `MaskedScatterINTEL`
- `ConvertHandleToImageINTEL`
- `ConvertHandleToSamplerINTEL`
- `ConvertHandleToSampledImageINTEL`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`
- `fn is_type(self: Self) -> bool` - Returns [`true`] if the given opcode is a type-declaring instruction.
- `fn is_constant(self: Self) -> bool` - Returns [`true`] if the given opcode is a constant-defining instruction.
- `fn is_annotation(self: Self) -> bool` - Returns [`true`] if the given opcode is an annotation instruction.
- `fn is_debug(self: Self) -> bool` - Returns [`true`] if the given opcode is a debug instruction.
- `fn is_control_flow(self: Self) -> bool` - Returns [`true`] if the given opcode is a control-flow instruction.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::OpenclDebuginfo100Op

*Enum*

[OpenCL.DebugInfo.100](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.opencl.debuginfo.100.grammar.json) extended instruction opcode

**Variants:**
- `DebugInfoNone`
- `DebugCompilationUnit`
- `DebugTypeBasic`
- `DebugTypePointer`
- `DebugTypeQualifier`
- `DebugTypeArray`
- `DebugTypeVector`
- `DebugTypedef`
- `DebugTypeFunction`
- `DebugTypeEnum`
- `DebugTypeComposite`
- `DebugTypeMember`
- `DebugTypeInheritance`
- `DebugTypePtrToMember`
- `DebugTypeTemplate`
- `DebugTypeTemplateParameter`
- `DebugTypeTemplateTemplateParameter`
- `DebugTypeTemplateParameterPack`
- `DebugGlobalVariable`
- `DebugFunctionDeclaration`
- `DebugFunction`
- `DebugLexicalBlock`
- `DebugLexicalBlockDiscriminator`
- `DebugScope`
- `DebugNoScope`
- `DebugInlinedAt`
- `DebugLocalVariable`
- `DebugInlinedVariable`
- `DebugDeclare`
- `DebugValue`
- `DebugOperation`
- `DebugExpression`
- `DebugMacroDef`
- `DebugMacroUndef`
- `DebugImportedEntity`
- `DebugSource`
- `DebugModuleINTEL`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::OpenclStd100Op

*Enum*

[OpenCL.std](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.opencl.std.100.grammar.json) extended instruction opcode

**Variants:**
- `acos`
- `acosh`
- `acospi`
- `asin`
- `asinh`
- `asinpi`
- `atan`
- `atan2`
- `atanh`
- `atanpi`
- `atan2pi`
- `cbrt`
- `ceil`
- `copysign`
- `cos`
- `cosh`
- `cospi`
- `erfc`
- `erf`
- `exp`
- `exp2`
- `exp10`
- `expm1`
- `fabs`
- `fdim`
- `floor`
- `fma`
- `fmax`
- `fmin`
- `fmod`
- `fract`
- `frexp`
- `hypot`
- `ilogb`
- `ldexp`
- `lgamma`
- `lgamma_r`
- `log`
- `log2`
- `log10`
- `log1p`
- `logb`
- `mad`
- `maxmag`
- `minmag`
- `modf`
- `nan`
- `nextafter`
- `pow`
- `pown`
- `powr`
- `remainder`
- `remquo`
- `rint`
- `rootn`
- `round`
- `rsqrt`
- `sin`
- `sincos`
- `sinh`
- `sinpi`
- `sqrt`
- `tan`
- `tanh`
- `tanpi`
- `tgamma`
- `trunc`
- `half_cos`
- `half_divide`
- `half_exp`
- `half_exp2`
- `half_exp10`
- `half_log`
- `half_log2`
- `half_log10`
- `half_powr`
- `half_recip`
- `half_rsqrt`
- `half_sin`
- `half_sqrt`
- `half_tan`
- `native_cos`
- `native_divide`
- `native_exp`
- `native_exp2`
- `native_exp10`
- `native_log`
- `native_log2`
- `native_log10`
- `native_powr`
- `native_recip`
- `native_rsqrt`
- `native_sin`
- `native_sqrt`
- `native_tan`
- `fclamp`
- `degrees`
- `fmax_common`
- `fmin_common`
- `mix`
- `radians`
- `step`
- `smoothstep`
- `sign`
- `cross`
- `distance`
- `length`
- `normalize`
- `fast_distance`
- `fast_length`
- `fast_normalize`
- `s_abs`
- `s_abs_diff`
- `s_add_sat`
- `u_add_sat`
- `s_hadd`
- `u_hadd`
- `s_rhadd`
- `u_rhadd`
- `s_clamp`
- `u_clamp`
- `clz`
- `ctz`
- `s_mad_hi`
- `u_mad_sat`
- `s_mad_sat`
- `s_max`
- `u_max`
- `s_min`
- `u_min`
- `s_mul_hi`
- `rotate`
- `s_sub_sat`
- `u_sub_sat`
- `u_upsample`
- `s_upsample`
- `popcount`
- `s_mad24`
- `u_mad24`
- `s_mul24`
- `u_mul24`
- `vloadn`
- `vstoren`
- `vload_half`
- `vload_halfn`
- `vstore_half`
- `vstore_half_r`
- `vstore_halfn`
- `vstore_halfn_r`
- `vloada_halfn`
- `vstorea_halfn`
- `vstorea_halfn_r`
- `shuffle`
- `shuffle2`
- `printf`
- `prefetch`
- `bitselect`
- `select`
- `u_abs`
- `u_abs_diff`
- `u_mul_hi`
- `u_mad_hi`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## spirv::OverflowModes

*Enum*

SPIR-V operand kind: [OverflowModes](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_overflow_modes_a_overflow_modes)

**Variants:**
- `WRAP`
- `SAT`
- `SAT_ZERO`
- `SAT_SYM`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::PackedVectorFormat

*Enum*

SPIR-V operand kind: [PackedVectorFormat](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_packed_vector_format_a_packed_vector_format)

**Variants:**
- `PackedVectorFormat4x8Bit`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::QuantizationModes

*Enum*

SPIR-V operand kind: [QuantizationModes](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_quantization_modes_a_quantization_modes)

**Variants:**
- `TRN`
- `TRN_ZERO`
- `RND`
- `RND_ZERO`
- `RND_INF`
- `RND_MIN_INF`
- `RND_CONV`
- `RND_CONV_ODD`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## spirv::REVISION

*Constant*: `u8`



## spirv::RawAccessChainOperands

*Struct*

SPIR-V operand kind: [RawAccessChainOperands](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_raw_access_chain_operands_a_raw_access_chain_operands)

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<RawAccessChainOperands>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<RawAccessChainOperands>` - Yield a set of contained named flags values.

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> RawAccessChainOperands`
  - `fn all_named() -> RawAccessChainOperands`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: RawAccessChainOperands) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## spirv::RayFlags

*Struct*

SPIR-V operand kind: [RayFlags](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_ray_flags_a_ray_flags)

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<RayFlags>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<RayFlags>` - Yield a set of contained named flags values.

**Traits:** Eq, PublicFlags, Copy

**Trait Implementations:**

- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> RayFlags`
  - `fn all_named() -> RayFlags`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: RayFlags) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`



## spirv::RayQueryCandidateIntersectionType

*Enum*

SPIR-V operand kind: [RayQueryCandidateIntersectionType](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_ray_query_candidate_intersection_type_a_ray_query_candidate_intersection_type)

**Variants:**
- `RayQueryCandidateIntersectionTriangleKHR`
- `RayQueryCandidateIntersectionAABBKHR`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::RayQueryCommittedIntersectionType

*Enum*

SPIR-V operand kind: [RayQueryCommittedIntersectionType](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_ray_query_committed_intersection_type_a_ray_query_committed_intersection_type)

**Variants:**
- `RayQueryCommittedIntersectionNoneKHR`
- `RayQueryCommittedIntersectionTriangleKHR`
- `RayQueryCommittedIntersectionGeneratedKHR`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::RayQueryIntersection

*Enum*

SPIR-V operand kind: [RayQueryIntersection](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_ray_query_intersection_a_ray_query_intersection)

**Variants:**
- `RayQueryCandidateIntersectionKHR`
- `RayQueryCommittedIntersectionKHR`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## spirv::SamplerAddressingMode

*Enum*

SPIR-V operand kind: [SamplerAddressingMode](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_sampler_addressing_mode_a_sampler_addressing_mode)

**Variants:**
- `None`
- `ClampToEdge`
- `Clamp`
- `Repeat`
- `RepeatMirrored`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## spirv::SamplerFilterMode

*Enum*

SPIR-V operand kind: [SamplerFilterMode](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_sampler_filter_mode_a_sampler_filter_mode)

**Variants:**
- `Nearest`
- `Linear`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## spirv::Scope

*Enum*

SPIR-V operand kind: [Scope](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_scope_a_scope)

**Variants:**
- `CrossDevice`
- `Device`
- `Workgroup`
- `Subgroup`
- `Invocation`
- `QueueFamily`
- `ShaderCallKHR`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`



## spirv::SelectionControl

*Struct*

SPIR-V operand kind: [SelectionControl](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_selection_control_a_selection_control)

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<SelectionControl>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<SelectionControl>` - Yield a set of contained named flags values.

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> SelectionControl`
  - `fn all_named() -> SelectionControl`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: SelectionControl) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`



## spirv::SourceLanguage

*Enum*

SPIR-V operand kind: [SourceLanguage](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_source_language_a_source_language)

**Variants:**
- `Unknown`
- `ESSL`
- `GLSL`
- `OpenCL_C`
- `OpenCL_CPP`
- `HLSL`
- `CPP_for_OpenCL`
- `SYCL`
- `HERO_C`
- `NZSL`
- `WGSL`
- `Slang`
- `Zig`
- `Rust`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## spirv::SpvAmdGcnShaderOp

*Enum*

[SPV_AMD_gcn_shader](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.spv-amd-gcn-shader.grammar.json) extended instruction opcode

**Variants:**
- `CubeFaceIndexAMD`
- `CubeFaceCoordAMD`
- `TimeAMD`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## spirv::SpvAmdShaderBallotOp

*Enum*

[SPV_AMD_shader_ballot](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.spv-amd-shader-ballot.grammar.json) extended instruction opcode

**Variants:**
- `SwizzleInvocationsAMD`
- `SwizzleInvocationsMaskedAMD`
- `WriteInvocationAMD`
- `MbcntAMD`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::SpvAmdShaderExplicitVertexParameterOp

*Enum*

[SPV_AMD_shader_explicit_vertex_parameter](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.spv-amd-shader-explicit-vertex-parameter.grammar.json) extended instruction opcode

**Variants:**
- `InterpolateAtVertexAMD`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## spirv::SpvAmdShaderTrinaryMinmaxOp

*Enum*

[SPV_AMD_shader_trinary_minmax](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.spv-amd-shader-trinary-minmax.grammar.json) extended instruction opcode

**Variants:**
- `FMin3AMD`
- `UMin3AMD`
- `SMin3AMD`
- `FMax3AMD`
- `UMax3AMD`
- `SMax3AMD`
- `FMid3AMD`
- `UMid3AMD`
- `SMid3AMD`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::StorageClass

*Enum*

SPIR-V operand kind: [StorageClass](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_storage_class_a_storage_class)

**Variants:**
- `UniformConstant`
- `Input`
- `Uniform`
- `Output`
- `Workgroup`
- `CrossWorkgroup`
- `Private`
- `Function`
- `Generic`
- `PushConstant`
- `AtomicCounter`
- `Image`
- `StorageBuffer`
- `TileImageEXT`
- `TileAttachmentQCOM`
- `NodePayloadAMDX`
- `CallableDataKHR`
- `IncomingCallableDataKHR`
- `RayPayloadKHR`
- `HitAttributeKHR`
- `IncomingRayPayloadKHR`
- `ShaderRecordBufferKHR`
- `PhysicalStorageBuffer`
- `HitObjectAttributeNV`
- `TaskPayloadWorkgroupEXT`
- `HitObjectAttributeEXT`
- `CodeSectionINTEL`
- `DeviceOnlyALTERA`
- `HostOnlyALTERA`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::StoreCacheControl

*Enum*

SPIR-V operand kind: [StoreCacheControl](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_store_cache_control_a_store_cache_control)

**Variants:**
- `UncachedINTEL`
- `WriteThroughINTEL`
- `WriteBackINTEL`
- `StreamingINTEL`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::TensorAddressingOperands

*Struct*

SPIR-V operand kind: [TensorAddressingOperands](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_tensor_addressing_operands_a_tensor_addressing_operands)

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<TensorAddressingOperands>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<TensorAddressingOperands>` - Yield a set of contained named flags values.

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> TensorAddressingOperands`
  - `fn all_named() -> TensorAddressingOperands`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: TensorAddressingOperands) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).



## spirv::TensorClampMode

*Enum*

SPIR-V operand kind: [TensorClampMode](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_tensor_clamp_mode_a_tensor_clamp_mode)

**Variants:**
- `Undefined`
- `Constant`
- `ClampToEdge`
- `Repeat`
- `RepeatMirrored`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## spirv::TensorOperands

*Struct*

SPIR-V operand kind: [TensorOperands](https://www.khronos.org/registry/spir-v/specs/unified1/SPIRV.html#_a_id_tensor_operands_a_tensor_operands)

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<TensorOperands>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<TensorOperands>` - Yield a set of contained named flags values.

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> TensorOperands`
  - `fn all_named() -> TensorOperands`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: TensorOperands) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.



## spirv::Tosa0010001Op

*Enum*

[TOSA.001000.1](https://github.com/KhronosGroup/SPIRV-Headers/blob/main/include/spirv/unified1/extinst.tosa.001000.1.grammar.json) extended instruction opcode

**Variants:**
- `ARGMAX`
- `AVG_POOL2D`
- `CONV2D`
- `CONV3D`
- `DEPTHWISE_CONV2D`
- `FFT2D`
- `MATMUL`
- `MAX_POOL2D`
- `RFFT2D`
- `TRANSPOSE_CONV2D`
- `CLAMP`
- `ERF`
- `SIGMOID`
- `TANH`
- `ADD`
- `ARITHMETIC_RIGHT_SHIFT`
- `BITWISE_AND`
- `BITWISE_OR`
- `BITWISE_XOR`
- `INTDIV`
- `LOGICAL_AND`
- `LOGICAL_LEFT_SHIFT`
- `LOGICAL_RIGHT_SHIFT`
- `LOGICAL_OR`
- `LOGICAL_XOR`
- `MAXIMUM`
- `MINIMUM`
- `MUL`
- `POW`
- `SUB`
- `TABLE`
- `ABS`
- `BITWISE_NOT`
- `CEIL`
- `CLZ`
- `COS`
- `EXP`
- `FLOOR`
- `LOG`
- `LOGICAL_NOT`
- `NEGATE`
- `RECIPROCAL`
- `RSQRT`
- `SIN`
- `SELECT`
- `EQUAL`
- `GREATER`
- `GREATER_EQUAL`
- `REDUCE_ALL`
- `REDUCE_ANY`
- `REDUCE_MAX`
- `REDUCE_MIN`
- `REDUCE_PRODUCT`
- `REDUCE_SUM`
- `CONCAT`
- `PAD`
- `RESHAPE`
- `REVERSE`
- `SLICE`
- `TILE`
- `TRANSPOSE`
- `GATHER`
- `SCATTER`
- `RESIZE`
- `CAST`
- `RESCALE`

**Methods:**

- `fn from_u32(n: u32) -> Option<Self>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## spirv::Word

*Type Alias*: `u32`



