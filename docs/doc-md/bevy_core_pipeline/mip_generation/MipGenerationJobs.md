**bevy_core_pipeline > mip_generation > MipGenerationJobs**

# Module: mip_generation::MipGenerationJobs

## Contents

**Functions**

- [`add`](#add) - Schedules the generation of mipmaps for an image.

---

## bevy_core_pipeline::mip_generation::MipGenerationJobs::add

*Function*

Schedules the generation of mipmaps for an image.

Mipmaps will be generated during the execution of the
[`generate_mips_for_phase`] system corresponding to the [`MipGenerationPhaseId`].
Note that, by default, Bevy doesn't automatically add any such system to
the render schedule; it's up to you to manually add that system.

```rust
fn add<impl Into<AssetId<Image>>>(self: & mut Self, phase: MipGenerationPhaseId, image: impl Trait)
```



