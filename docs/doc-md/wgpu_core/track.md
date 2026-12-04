**wgpu_core > track**

# Module: track

## Contents

**Structs**

- [`InvalidUse`](#invaliduse) - Pretty print helper that shows helpful descriptions of a conflicting usage.

**Enums**

- [`ResourceUsageCompatibilityError`](#resourceusagecompatibilityerror)

---

## wgpu_core::track::InvalidUse

*Struct*

Pretty print helper that shows helpful descriptions of a conflicting usage.

**Generic Parameters:**
- T



## wgpu_core::track::ResourceUsageCompatibilityError

*Enum*

**Variants:**
- `Buffer{ res: crate::ResourceErrorIdent, invalid_use: InvalidUse<wgt::BufferUses> }`
- `Texture{ res: crate::ResourceErrorIdent, mip_levels: ops::Range<u32>, array_layers: ops::Range<u32>, invalid_use: InvalidUse<wgt::TextureUses> }`



