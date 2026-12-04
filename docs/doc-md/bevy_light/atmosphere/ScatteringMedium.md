**bevy_light > atmosphere > ScatteringMedium**

# Module: atmosphere::ScatteringMedium

## Contents

**Functions**

- [`earth`](#earth) - Returns a scattering medium representing an earth atmosphere.
- [`mars`](#mars) - Returns a scattering medium representing a Martian atmosphere [Schneegans et al. 2024].

---

## bevy_light::atmosphere::ScatteringMedium::earth

*Function*

Returns a scattering medium representing an earth atmosphere.

Uses physically-based scale heights from Earth's atmosphere, assuming
a 60 km atmosphere height:
- Rayleigh (molecular) scattering: 8 km scale height
- Mie (aerosol) scattering: 1.2 km scale height

```rust
fn earth(falloff_resolution: u32, phase_resolution: u32) -> Self
```



## bevy_light::atmosphere::ScatteringMedium::mars

*Function*

Returns a scattering medium representing a Martian atmosphere [Schneegans et al. 2024].

Constituents:
- Rayleigh: carbon dioxide
- Dust: wavelength-dependent Mie phase, double-exponential density

Requires an Nx1 chromatic phase texture for the dust term.

[Schneegans et al. 2024]: https://doi.org/10.1111/cgf.15010

```rust
fn mars(falloff_resolution: u32, phase_resolution: u32, dust_phase: Handle<Image>) -> Self
```



