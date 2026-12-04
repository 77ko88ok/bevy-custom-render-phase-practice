**wgpu_types > surface > DisplayHdrInfo**

# Module: surface::DisplayHdrInfo

## Contents

**Functions**

- [`tone_map_headroom`](#tone_map_headroom) - Best-effort tone-map headroom: the linear multiplier of SDR white the

---

## wgpu_types::surface::DisplayHdrInfo::tone_map_headroom

*Function*

Best-effort tone-map headroom: the linear multiplier of SDR white the
display can drive before clipping. This is the single value most
tone-mappers want, with the subjective parts left to the application.

Resolution order, first match wins:
1. Apple EDR: [`DisplayHeadroom::current`] (already a multiplier).
2. `Some(1.0)` when [`DisplayCoarseRange::high_dynamic_range`] is
   `Some(false)` — a definitively-SDR display (Windows and the web both set
   this flag for an SDR output). Its panel peak may sit above its SDR white,
   but that ratio isn't headroom you can drive, so it isn't reported as
   such.
3. Absolute nits: `max_nits / sdr_white_nits`, when both are known and
   `sdr_white_nits > 0.0`.
4. Otherwise `None`: the available figures don't pin a multiplier (e.g.
   `max_nits` known but `sdr_white_nits` unknown).

Use `unwrap_or(1.0)` on the result for the SDR fallback. Never returns a
non-finite value.

```rust
fn tone_map_headroom(self: &Self) -> Option<f32>
```



