**wgpu_core > timestamp_normalization**

# Module: timestamp_normalization

## Contents

**Enums**

- [`TimestampNormalizerInitError`](#timestampnormalizeriniterror)

---

## wgpu_core::timestamp_normalization::TimestampNormalizerInitError

*Enum*

**Variants:**
- `BindGroupLayout(crate::DeviceError)`
- `ParseWgsl(naga::error::ShaderError<naga::front::wgsl::ParseError>)`
- `ValidateWgsl(naga::error::ShaderError<naga::WithSpan<naga::valid::ValidationError>>)`
- `CreateShaderModule(crate::CreateShaderModuleError)`
- `PipelineLayout(crate::DeviceError)`
- `ComputePipeline(crate::CreateComputePipelineError)`



