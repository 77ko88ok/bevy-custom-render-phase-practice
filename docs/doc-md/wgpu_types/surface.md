**wgpu_types > surface**

# Module: surface

## Contents

**Structs**

- [`DisplayChromaticity`](#displaychromaticity) - CIE 1931 xy chromaticity of a display's primaries and white point. Each
- [`DisplayCoarseRange`](#displaycoarserange) - Coarse, boolean dynamic-range and gamut signal.
- [`DisplayHdrInfo`](#displayhdrinfo) - HDR and luminance characteristics of the display backing a [`Surface`], as
- [`DisplayHeadroom`](#displayheadroom) - Relative EDR headroom (Apple): unitless multipliers over current SDR white,
- [`DisplayLuminance`](#displayluminance) - Absolute luminance levels in nits (cd/m²). Populated only on Windows (via
- [`PresentationTimestamp`](#presentationtimestamp) - Nanosecond timestamp used by the presentation engine.
- [`SurfaceCapabilities`](#surfacecapabilities) - Defines the capabilities of a given surface and adapter.
- [`SurfaceColorSpaces`](#surfacecolorspaces) - A set of [`SurfaceColorSpace`]s supported by a surface for a particular
- [`SurfaceConfiguration`](#surfaceconfiguration) - Configures a [`Surface`] for presentation.
- [`SurfaceFormatCapabilities`](#surfaceformatcapabilities) - A texture format supported by a surface, together with the color spaces

**Enums**

- [`CompositeAlphaMode`](#compositealphamode) - Specifies how the alpha channel of the textures should be handled during
- [`DisplayGamut`](#displaygamut) - Coarse gamut classification, mirroring CSS `color-gamut`.
- [`PresentMode`](#presentmode) - Timing and queueing with which frames are actually displayed to the user.
- [`SurfaceColorSpace`](#surfacecolorspace) - The color space in which the presentation engine interprets the values
- [`SurfaceStatus`](#surfacestatus) - Status of the received surface image.

---

## wgpu_types::surface::CompositeAlphaMode

*Enum*

Specifies how the alpha channel of the textures should be handled during
compositing.

**Variants:**
- `Auto` - Chooses either `Opaque` or `Inherit` automatically, depending on the
- `Opaque` - The alpha channel, if it exists, of the textures is ignored in the
- `PreMultiplied` - The alpha channel, if it exists, of the textures is respected in the
- `PostMultiplied` - The alpha channel, if it exists, of the textures is respected in the
- `Inherit` - The alpha channel, if it exists, of the textures is unknown for processing

**Traits:** Copy, Eq

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::surface::DisplayChromaticity

*Struct*

CIE 1931 xy chromaticity of a display's primaries and white point. Each
coordinate is `[x, y]`; a coordinate the platform omits is `None`.

**Fields:**
- `red: Option<[f32; 2]>` - xy of the red primary.
- `green: Option<[f32; 2]>` - xy of the green primary.
- `blue: Option<[f32; 2]>` - xy of the blue primary.
- `white: Option<[f32; 2]>` - xy of the white point.

**Traits:** Copy

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_types::surface::DisplayCoarseRange

*Struct*

Coarse, boolean dynamic-range and gamut signal.

This is the only luminance-adjacent data the web exposes, and a useful
cross-check on other platforms.

**Fields:**
- `high_dynamic_range: Option<bool>` - CSS `@media (dynamic-range: high)`: the display *can* present HDR-range
- `gamut: Option<DisplayGamut>` - Best gamut bucket the display covers (CSS `color-gamut`).

**Traits:** Eq, Copy

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## wgpu_types::surface::DisplayGamut

*Enum*

Coarse gamut classification, mirroring CSS `color-gamut`.

These variants are **not** ordered by containment; do not rely on their
declaration order to compare gamut sizes.

**Variants:**
- `Srgb` - Approximately sRGB / Rec.709.
- `DisplayP3` - Approximately Display-P3.
- `Rec2020` - Approximately Rec.2020.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wgpu_types::surface::DisplayHdrInfo

*Struct*

HDR and luminance characteristics of the display backing a [`Surface`], as
reported by the platform at query time.

This describes the display; it does not configure it. Set the output color
space through [`SurfaceConfiguration::color_space`]; wgpu does not write HDR
metadata (`vkSetHdrMetadataEXT` / DXGI `SetHDRMetaData`).

Use it for tone mapping, not to decide whether to enable HDR - that is a
capability question for [`SurfaceCapabilities`], and holds even when the panel
has no headroom right now. The live highlight multiplier is
[`tone_map_headroom`](Self::tone_map_headroom).

The values change as the display does, so re-query after the surface moves or
resizes or the display configuration changes.

Every field is [`Option`] and no platform reports them all; `None` means
unknown, never zero and never SDR (Windows reports nits, macOS only a headroom
multiplier). The numbers are advisory hints, not contracts: OS/EDID figures run
optimistic and report the panel's claim, not what survives the compositor.

[`Surface`]: ../wgpu/struct.Surface.html

**Fields:**
- `luminance: Option<DisplayLuminance>` - Absolute-nit luminance levels. `Some` only on platforms that report
- `headroom: Option<DisplayHeadroom>` - Relative EDR-headroom multipliers. `Some` only on Apple. `None`
- `chromaticity: Option<DisplayChromaticity>` - Chromaticity of the display's primaries and white point (CIE 1931 xy).
- `coarse: Option<DisplayCoarseRange>` - Coarse, boolean dynamic-range + gamut bucket. The only luminance-adjacent
- `bits_per_color: Option<u8>` - Output signal bit depth, e.g. `8` / `10` / `12` (DXGI `BitsPerColor`).

**Methods:**

- `fn tone_map_headroom(self: &Self) -> Option<f32>` - Best-effort tone-map headroom: the linear multiplier of SDR white the

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::surface::DisplayHeadroom

*Struct*

Relative EDR headroom (Apple): unitless multipliers over current SDR white,
where `1.0` means no headroom. Moves with brightness, ambient light, battery,
and which display the window is on. Apple exposes no absolute-nit equivalent,
so this is separate from [`DisplayLuminance`] and can't be converted to nits.

Populated only on macOS; `None` on iOS, tvOS, and visionOS.

**Fields:**
- `current: Option<f32>` - Headroom available *right now* (`maximumExtendedDynamicRangeColorComponentValue`
- `potential: Option<f32>` - Headroom the display could reach under ideal conditions
- `reference: Option<f32>` - Headroom for reference-white content

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_types::surface::DisplayLuminance

*Struct*

Absolute luminance levels in nits (cd/m²). Populated only on Windows (via
DXGI); `None` on every other platform.

Advisory: OS/EDID figures run optimistic. A `0.0` from the OS stays
`Some(0.0)`; absence is `None`. These are achromatic (luminance = CIE Y), not a
per-color ceiling: a display can't reach [`max_nits`](Self::max_nits) at a
saturated chromaticity. Pair them with [`DisplayChromaticity`] for gamut mapping.

**Fields:**
- `max_nits: Option<f32>` - Peak luminance of a small patch, nits. DXGI `MaxLuminance`.
- `max_full_frame_nits: Option<f32>` - Sustained full-white-frame luminance, nits: the ceiling for a fully-lit
- `min_nits: Option<f32>` - Minimum (black) luminance, nits. DXGI `MinLuminance`.
- `sdr_white_nits: Option<f32>` - Luminance the OS maps SDR reference white to, nits; moves with the

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_types::surface::PresentMode

*Enum*

Timing and queueing with which frames are actually displayed to the user.

Use this as part of a [`SurfaceConfiguration`] to control the behavior of
[`SurfaceTexture::present()`].

Some modes are only supported by some backends.
You can use one of the `Auto*` modes, [`Fifo`](Self::Fifo),
or choose one of the supported modes from [`SurfaceCapabilities::present_modes`].

[presented]: ../wgpu/struct.SurfaceTexture.html#method.present
[`SurfaceTexture::present()`]: ../wgpu/struct.SurfaceTexture.html#method.present

**Variants:**
- `AutoVsync` - Chooses the first supported mode out of:
- `AutoNoVsync` - Chooses the first supported mode out of:
- `Fifo` - Presentation frames are kept in a First-In-First-Out queue approximately 3 frames
- `FifoRelaxed` - Presentation frames are kept in a First-In-First-Out queue approximately 3 frames
- `Immediate` - Presentation frames are not queued at all. The moment a present command
- `Mailbox` - Presentation frames are kept in a single-frame queue. Every vertical blanking period,

**Traits:** Copy, Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_types::surface::PresentationTimestamp

*Struct*

Nanosecond timestamp used by the presentation engine.

The specific clock depends on the window system integration (WSI) API used.

<table>
<tr>
    <td>WSI</td>
    <td>Clock</td>
</tr>
<tr>
    <td>IDXGISwapchain</td>
    <td><a href="https://docs.microsoft.com/en-us/windows/win32/api/profileapi/nf-profileapi-queryperformancecounter">QueryPerformanceCounter</a></td>
</tr>
<tr>
    <td>IPresentationManager</td>
    <td><a href="https://docs.microsoft.com/en-us/windows/win32/api/realtimeapiset/nf-realtimeapiset-queryinterrupttimeprecise">QueryInterruptTimePrecise</a></td>
</tr>
<tr>
    <td>CAMetalLayer</td>
    <td><a href="https://developer.apple.com/documentation/kernel/1462446-mach_absolute_time">mach_absolute_time</a></td>
</tr>
<tr>
    <td>VK_GOOGLE_display_timing</td>
    <td><a href="https://linux.die.net/man/3/clock_gettime">clock_gettime(CLOCK_MONOTONIC)</a></td>
</tr>
</table>

**Tuple Struct**: `(u128)`

**Methods:**

- `fn is_invalid(self: Self) -> bool` - Returns true if this timestamp is the invalid timestamp.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## wgpu_types::surface::SurfaceCapabilities

*Struct*

Defines the capabilities of a given surface and adapter.

**Fields:**
- `formats: alloc::vec::Vec<crate::TextureFormat>` - List of supported formats to use with the given adapter. The first format in the vector is preferred.
- `format_capabilities: alloc::vec::Vec<SurfaceFormatCapabilities>` - List of supported formats together with the color spaces supported for
- `present_modes: alloc::vec::Vec<PresentMode>` - List of supported presentation modes to use with the given adapter.
- `alpha_modes: alloc::vec::Vec<CompositeAlphaMode>` - List of supported alpha modes to use with the given adapter.
- `usages: crate::TextureUsages` - Bitflag of supported texture usages for the surface to use with the given adapter.

**Methods:**

- `fn color_spaces(self: &Self, format: TextureFormat) -> SurfaceColorSpaces` - Returns the set of color spaces supported for the given format, or an

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## wgpu_types::surface::SurfaceColorSpace

*Enum*

The color space in which the presentation engine interprets the values
written to a surface texture.

A color space defines the *primaries*, *white point*, and *transfer
function* of the output signal (see the Terminology section below),
following the same convention as [CSS predefined color spaces] and
[`VkColorSpaceKHR`].
It does **not** change the texel format of the surface; it changes how the
compositor / display pipeline interprets those texels.

Support is queried via [`SurfaceCapabilities`], which reports a set of
[`SurfaceColorSpaces`] for every supported texture format. Selecting a
color space other than [`Srgb`](Self::Srgb) is how an application opts a
surface into high-dynamic-range (HDR) or wide-color-gamut output on
platforms that support it.

New to HDR? The `wgpu` crate's top-level docs include a [color space and HDR
primer] covering the concepts and the steps to get HDR output on screen.

# Terminology

Each variant is described by four properties:

* **Primaries** (the *gamut*): the chromaticities of the red, green, and
  blue that color values address, and so the range of colors that can be
  expressed. [BT.709] (the sRGB / HDTV primaries) is the standard-gamut set;
  [Display P3] and [BT.2020] are progressively wider.
* **White point**: the chromaticity produced by equal red, green, and blue.
  Every color space here uses [D65], the standard daylight white.
* **Transfer function** (the *OETF*): how stored values map to light, such
  as the [sRGB] transfer function, a linear transfer, or an HDR transfer
  function like [PQ] or [HLG]. Your shader applies this encoding transfer
  function; the display applies the inverse (the *EOTF*). Except for writes
  to an `*Srgb` texture format (where the hardware applies the sRGB encoding
  for you), wgpu does **not** encode for you: the values your shader writes
  to the surface texture must already be in whatever encoding the chosen
  color space expects (linear for a linear transfer). The [HDR surface
  example] shows the encoder each variant expects.
* **Dynamic range**: standard dynamic range (SDR), where `1.0` is reference
  (SDR) white and values outside 0.0..=1.0 are clamped, or high dynamic
  range (HDR), where `(1.0, 1.0, 1.0)` is SDR reference white and values
  above `1.0` drive brighter-than-SDR output on HDR displays.

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 460 452" width="460" height="452" font-family="sans-serif"><title>CIE 1931 chromaticity diagram with sRGB, Display-P3 and BT.2020 gamut triangles</title><desc>The red, green and blue primaries of sRGB/BT.709, Display-P3 and BT.2020 plotted as nested triangles inside the CIE 1931 spectral locus, sharing the D65 white point. A wider triangle can express more colors.</desc>
<style>.ax{stroke:#888;stroke-width:1;fill:none}.lbl{fill:#888;font-size:13px}.tick{fill:#888;font-size:10px}.gname{font-size:13px;font-weight:bold}</style>
<line class="ax" x1="58.0" y1="410.0" x2="440.0" y2="410.0"/><line class="ax" x1="58.0" y1="410.0" x2="58.0" y2="30.0"/>
<line class="ax" x1="58.0" y1="410.0" x2="58.0" y2="414.0"/><text class="tick" x="58.0" y="425.0" text-anchor="middle">0</text><line class="ax" x1="159.9" y1="410.0" x2="159.9" y2="414.0"/><text class="tick" x="159.9" y="425.0" text-anchor="middle">0.2</text><line class="ax" x1="261.7" y1="410.0" x2="261.7" y2="414.0"/><text class="tick" x="261.7" y="425.0" text-anchor="middle">0.4</text><line class="ax" x1="363.6" y1="410.0" x2="363.6" y2="414.0"/><text class="tick" x="363.6" y="425.0" text-anchor="middle">0.6</text><line class="ax" x1="54.0" y1="410.0" x2="58.0" y2="410.0"/><text class="tick" x="51.0" y="413.0" text-anchor="end">0</text><line class="ax" x1="54.0" y1="320.6" x2="58.0" y2="320.6"/><text class="tick" x="51.0" y="323.6" text-anchor="end">0.2</text><line class="ax" x1="54.0" y1="231.2" x2="58.0" y2="231.2"/><text class="tick" x="51.0" y="234.2" text-anchor="end">0.4</text><line class="ax" x1="54.0" y1="141.8" x2="58.0" y2="141.8"/><text class="tick" x="51.0" y="144.8" text-anchor="end">0.6</text><line class="ax" x1="54.0" y1="52.4" x2="58.0" y2="52.4"/><text class="tick" x="51.0" y="55.4" text-anchor="end">0.8</text>
<text class="lbl" x="249" y="440.0" text-anchor="middle">CIE x</text>
<text class="lbl" x="20" y="220" text-anchor="middle" transform="rotate(-90 20 220)">CIE y</text>
<polygon points="146.7,407.8 146.5,407.8 146.3,407.9 145.9,407.9 145.3,407.7 144.0,406.9 141.7,405.1 137.8,402.1 131.3,396.7 121.2,384.2 104.5,350.7 81.1,278.1 62.2,169.3 65.1,74.6 95.8,37.2 136.8,49.7 174.9,72.8 211.6,100.5 248.0,130.8 284.2,162.0 319.0,192.5 351.0,220.4 377.4,243.5 397.1,260.7 410.2,272.2 418.6,279.5 424.2,284.4 427.8,287.5 429.8,289.3 430.8,290.2 431.5,290.8 432.2,291.4" fill="#9999991f" stroke="#9a9a9a" stroke-width="1"/>
<polygon points="418.6,279.5 144.6,53.7 124.7,389.4" fill="#5b7bff14" stroke="#6f8cff" stroke-width="1.6" stroke-dasharray="5 3"/>
<polygon points="404.3,266.9 193.0,101.5 134.4,383.2" fill="#23a86620" stroke="#23a866" stroke-width="1.6" stroke-dasharray="2 2"/>
<polygon points="384.0,262.5 210.8,141.8 134.4,383.2" fill="#ff444418" stroke="#ee5555" stroke-width="1.8"/>
<circle cx="217.3" cy="262.9" r="3.2" fill="#888"/>
<text class="tick" x="224.3" y="265.9" fill="#aaa">D65</text>
<text class="gname" x="225" y="230" fill="#ee5555">sRGB / BT.709</text>
<text class="gname" x="210.8" y="88.1" fill="#23a866">Display-P3</text>
<text class="gname" x="147.1" y="45.6" fill="#6f8cff">BT.2020</text>
</svg>

*The primaries of each color space form a triangle on the CIE 1931
chromaticity diagram; colors inside it are expressible, colors outside are
not. [`Srgb`](Self::Srgb) uses the [BT.709] gamut;
[`DisplayP3`](Self::DisplayP3) and [`Bt2100Pq`](Self::Bt2100Pq)'s [BT.2020]
are progressively wider. All share the [D65] white point.*

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 170" width="540" height="170" font-family="sans-serif"><title>SDR vs HDR value range number line</title><desc>A number line: 0.0 black, 0 to 1 is the SDR range, 1.0 is SDR reference white, values above 1.0 are HDR headroom up to the display's peak.</desc><style>.t{font-size:12px;fill:#888}.tb{font-size:12px;fill:#888;font-weight:bold}.cap{font-size:11px;fill:#888}.ax{stroke:#888;stroke-width:1.5}</style><!-- SDR band 0..1 : x 50..300 ; HDR band 1..peak : x 300..500 --><defs><linearGradient id="sdr" x1="0" x2="1"><stop offset="0" stop-color="#111"/><stop offset="1" stop-color="#dddddd"/></linearGradient><linearGradient id="hdr" x1="0" x2="1"><stop offset="0" stop-color="#dddddd"/><stop offset="1" stop-color="#ffffff"/></linearGradient></defs><!-- SDR band --><rect x="50" y="50" width="250" height="34" fill="url(#sdr)" stroke="#888" stroke-width="1"/><!-- HDR band (outlined, brighter-than-white headroom) --><rect x="300" y="50" width="200" height="34" fill="url(#hdr)" stroke="#888" stroke-width="1" stroke-dasharray="5 3"/><!-- baseline + ticks --><line class="ax" x1="50" y1="96" x2="500" y2="96"/><g><line class="ax" x1="50" y1="90" x2="50" y2="102"/><line class="ax" x1="300" y1="88" x2="300" y2="104"/><line class="ax" x1="500" y1="90" x2="500" y2="102"/></g><text class="t" x="50" y="120" text-anchor="middle">0.0</text><text class="tb" x="300" y="120" text-anchor="middle">1.0</text><text class="t" x="500" y="120" text-anchor="middle">peak</text><!-- region labels --><text class="t" x="175" y="40" text-anchor="middle">SDR range</text><text class="t" x="400" y="40" text-anchor="middle">HDR headroom (&gt; 1.0)</text><!-- callouts --><text class="t" x="50" y="137" text-anchor="middle">black</text><text class="t" x="300" y="137" text-anchor="middle">SDR reference white</text><text class="t" x="500" y="137" text-anchor="middle">display peak</text><text class="cap" x="50" y="160">SDR clamps at 1.0. HDR drives values above 1.0, up to the display's headroom.</text></svg>

*`0.0` is black and `1.0` is SDR reference white. [`Srgb`](Self::Srgb) and
[`DisplayP3`](Self::DisplayP3) clamp above `1.0`; the extended-range and HDR
color spaces drive values above `1.0` as brighter-than-SDR output, up to the
display's headroom (query it via [`DisplayHdrInfo::tone_map_headroom`]).*

# Extended-range variants: linear vs encoded

The extended-range color spaces come in two forms that share a range but
differ in transfer: [`ExtendedSrgbLinear`](Self::ExtendedSrgbLinear) carries
a **linear** signal, while [`ExtendedSrgb`](Self::ExtendedSrgb) and
[`ExtendedDisplayP3`](Self::ExtendedDisplayP3) carry the **sRGB-encoded**
(gamma) signal: the sRGB transfer function is applied as usual and then
continued to values above `1.0` (brighter than SDR white) and below `0.0`
(colors outside the base gamut). Pick by whether the values your shader
writes to the surface texture are linear or encoded; confusing the two is the
most common HDR setup mistake.

# Web (WebGPU) backend

Browsers do not expose these named color spaces directly. A WebGPU canvas is
configured with a [`colorSpace`] (only `"srgb"` or `"display-p3"`) plus a
separate [`toneMapping`] mode (`"standard"` or `"extended"`), so on the web
wgpu offers only the combinations that pair can produce: [`Srgb`](Self::Srgb)
and [`DisplayP3`](Self::DisplayP3) with standard tone mapping, plus their
extended-range HDR forms [`ExtendedSrgb`](Self::ExtendedSrgb) and
[`ExtendedDisplayP3`](Self::ExtendedDisplayP3) with extended tone mapping.
There is no linear-transfer canvas color space, so
[`ExtendedSrgbLinear`](Self::ExtendedSrgbLinear) (scRGB) is native-only, and
[`Bt2100Pq`](Self::Bt2100Pq) and [`Bt2100Hlg`](Self::Bt2100Hlg) are
unavailable (browsers expose no PQ or HLG canvas signaling).

[CSS predefined color spaces]: https://www.w3.org/TR/css-color-4/#predefined
[`VkColorSpaceKHR`]: https://registry.khronos.org/vulkan/specs/latest/man/html/VkColorSpaceKHR.html

[BT.709]: https://www.itu.int/rec/R-REC-BT.709
[BT.2020]: https://www.itu.int/rec/R-REC-BT.2020
[Display P3]: https://en.wikipedia.org/wiki/DCI-P3#Display_P3
[D65]: https://en.wikipedia.org/wiki/Standard_illuminant#D65_values
[sRGB]: https://registry.color.org/rgb-registry/srgb
[PQ]: https://en.wikipedia.org/wiki/Perceptual_quantizer
[HLG]: https://www.itu.int/rec/R-REC-BT.2100
[HDR surface example]: https://github.com/gfx-rs/wgpu/tree/trunk/examples/standalone/03_hdr_surface

[`colorSpace`]: https://www.w3.org/TR/webgpu/#dom-gpucanvasconfiguration-colorspace
[`toneMapping`]: https://www.w3.org/TR/webgpu/#gpucanvastonemappingmode
[color space and HDR primer]: ../wgpu/index.html#surface-color-spaces-and-hdr-output

**Variants:**
- `Auto` - Let the backend choose a color space, reproducing wgpu's historical
- `Srgb` - The sRGB color space: BT.709 primaries, D65 white point, sRGB transfer
- `ExtendedSrgbLinear` - Extended linear sRGB, also known as [scRGB] (the **linear** encoding of
- `DisplayP3` - The [Display P3] color space: P3 primaries, D65 white point, sRGB
- `Bt2100Pq` - BT.2100 perceptual quantization (HDR10): BT.2020/2100 primaries, D65 white
- `Bt2100Hlg` - BT.2100 hybrid log-gamma: BT.2020/2100 primaries, D65 white point, [HLG]
- `ExtendedSrgb` - Extended-range sRGB (encoded): BT.709 primaries, D65 white point, the
- `ExtendedDisplayP3` - Extended-range Display-P3 (encoded): P3 primaries, D65 white point, the

**Methods:**

- `fn to_color_spaces(self: Self) -> Option<SurfaceColorSpaces>` - Returns the [`SurfaceColorSpaces`] flag set holding just this color space,
- `fn is_hdr(self: Self) -> bool` - Whether this is a high-dynamic-range color space: one that drives values

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wgpu_types::surface::SurfaceColorSpaces

*Struct*

A set of [`SurfaceColorSpace`]s supported by a surface for a particular
texture format.

Reported per format in [`SurfaceCapabilities::formats`] via
[`SurfaceFormatCapabilities`].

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
- `fn iter(self: &Self) -> $crate::iter::Iter<SurfaceColorSpaces>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<SurfaceColorSpaces>` - Yield a set of contained named flags values.

**Traits:** PublicFlags, Copy, Eq

**Trait Implementations:**

- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> SurfaceColorSpaces`
  - `fn all_named() -> SurfaceColorSpaces`
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: SurfaceColorSpaces) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.



## wgpu_types::surface::SurfaceConfiguration

*Struct*

Configures a [`Surface`] for presentation.

[`Surface`]: ../wgpu/struct.Surface.html

**Generic Parameters:**
- V

**Fields:**
- `usage: crate::TextureUsages` - The usage of the swap chain. The only usage guaranteed to be supported is [`TextureUsages::RENDER_ATTACHMENT`].
- `format: crate::TextureFormat` - The texture format of the swap chain. The only formats that are guaranteed are
- `color_space: SurfaceColorSpace` - The color space in which the presentation engine interprets the values
- `width: u32` - Width of the swap chain. Must be the same size as the surface, and nonzero.
- `height: u32` - Height of the swap chain. Must be the same size as the surface, and nonzero.
- `present_mode: PresentMode` - Presentation mode of the swap chain. Fifo is the only mode guaranteed to be supported.
- `desired_maximum_frame_latency: u32` - Desired maximum number of monitor refreshes between a [`Surface::get_current_texture`] call and the
- `alpha_mode: CompositeAlphaMode` - Specifies how the alpha channel of the textures should be handled during compositing.
- `view_formats: V` - Specifies what view formats will be allowed when calling `Texture::create_view` on the texture returned by `Surface::get_current_texture`.

**Methods:**

- `fn map_view_formats<'a, M, impl FnOnce(&'a V) -> M>(self: &'a Self, fun: impl Trait) -> SurfaceConfiguration<M>` - Map `view_formats` of the texture descriptor into another.

**Traits:** Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::surface::SurfaceFormatCapabilities

*Struct*

A texture format supported by a surface, together with the color spaces
in which the surface can present it.

**Fields:**
- `format: crate::TextureFormat` - The texture format.
- `color_spaces: SurfaceColorSpaces` - The set of color spaces the surface supports for this format.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## wgpu_types::surface::SurfaceStatus

*Enum*

Status of the received surface image.

**Variants:**
- `Good` - No issues.
- `Suboptimal` - The swap chain is operational, but it does no longer perfectly
- `Timeout` - Unable to get the next frame, timed out.
- `Occluded` - The window is occluded (e.g. minimized or behind another window).
- `Outdated` - The surface under the swap chain has changed.
- `Lost` - The surface under the swap chain is lost.
- `Validation` - `Surface::get_current_texture` has hit a validation error which was caught

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



