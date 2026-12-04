**sysinfo > windows**

# Module: windows

## Contents

**Constants**

- [`IS_SUPPORTED_SYSTEM`](#is_supported_system) - Returns `true` if this OS is supported. Please refer to the

---

## sysinfo::windows::IS_SUPPORTED_SYSTEM

*Constant*: `bool`

Returns `true` if this OS is supported. Please refer to the
[crate-level documentation](index.html) to get the list of supported OSes.

```
if sysinfo::IS_SUPPORTED_SYSTEM {
    println!("This OS is supported!");
} else {
    println!("This OS isn't supported (yet?).");
}
```



