**wgpu_core > command > bind**

# Module: command::bind

## Contents

**Enums**

- [`BinderError`](#bindererror)

---

## wgpu_core::command::bind::BinderError

*Enum*

**Variants:**
- `MissingBindGroup{ index: usize, pipeline: crate::ResourceErrorIdent }`
- `IncompatibleBindGroup{ expected_bgl: crate::ResourceErrorIdent, assigned_bgl: crate::ResourceErrorIdent, assigned_bg: crate::ResourceErrorIdent, index: usize, pipeline: crate::ResourceErrorIdent, inner: crate::error::MultiError }`



