**wgpu_types > instance > InstanceFlags**

# Module: instance::InstanceFlags

## Contents

**Functions**

- [`debugging`](#debugging) - Enable recommended debugging and validation flags.
- [`empty`](#empty) - Get a flags value with all bits unset.
- [`with_env`](#with_env) - Takes the given flags, modifies them based on the environment variables, and returns the result.

---

## wgpu_types::instance::InstanceFlags::debugging

*Function*

Enable recommended debugging and validation flags.

```rust
fn debugging() -> Self
```



## wgpu_types::instance::InstanceFlags::empty

*Function*

Get a flags value with all bits unset.

```rust
fn empty() -> Self
```



## wgpu_types::instance::InstanceFlags::with_env

*Function*

Takes the given flags, modifies them based on the environment variables, and returns the result.

- If an environment variable is set to anything but "0", the corresponding flag is set.
- If the value is "0", the flag is unset.
- If the environment variable is not present, then the flag retains its initial value.

For example `let flags = InstanceFlags::debugging().with_env();` with `WGPU_VALIDATION=0`
does not contain [`InstanceFlags::VALIDATION`].

The environment variables are named after the flags prefixed with "WGPU_". For example:
- `WGPU_DEBUG`
- `WGPU_VALIDATION`
- `WGPU_DISCARD_HAL_LABELS`
- `WGPU_ALLOW_UNDERLYING_NONCOMPLIANT_ADAPTER`
- `WGPU_GPU_BASED_VALIDATION`
- `WGPU_VALIDATION_INDIRECT_CALL`
- `WGPU_STRICT_WEBGPU_COMPLIANCE`

```rust
fn with_env(self: Self) -> Self
```



