**wgpu_types > shader > ShaderRuntimeChecks**

# Module: shader::ShaderRuntimeChecks

## Contents

**Functions**

- [`checked`](#checked) - Creates a new configuration where the shader is fully checked.
- [`unchecked`](#unchecked) - Creates a new configuration where none of the checks are performed.

---

## wgpu_types::shader::ShaderRuntimeChecks::checked

*Function*

Creates a new configuration where the shader is fully checked.

```rust
fn checked() -> Self
```



## wgpu_types::shader::ShaderRuntimeChecks::unchecked

*Function*

Creates a new configuration where none of the checks are performed.

# Safety

See the documentation for the `set_*` methods for the safety requirements
of each sub-configuration.

```rust
fn unchecked() -> Self
```



