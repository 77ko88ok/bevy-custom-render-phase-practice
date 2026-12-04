**parley > layout > run**

# Module: layout::run

## Contents

**Structs**

- [`Run`](#run) - Sequence of clusters with a single font and style.
- [`RunMetrics`](#runmetrics) - Metrics information for a run.

---

## parley::layout::run::Run

*Struct*

Sequence of clusters with a single font and style.

**Generic Parameters:**
- 'a
- B

**Methods:**

- `fn index(self: &Self) -> usize` - Returns the index of the run within the line.
- `fn font(self: &Self) -> &FontData` - Returns the font for the run.
- `fn font_size(self: &Self) -> f32` - Returns the font size for the run.
- `fn font_attrs(self: &Self) -> &fontique::Attributes` - Returns the font attributes for the run.
- `fn synthesis(self: &Self) -> Synthesis` - Returns the synthesis suggestions for the font associated with the run.
- `fn normalized_coords(self: &Self) -> &[i16]` - Returns the normalized variation coordinates for the font associated
- `fn metrics(self: &Self) -> &RunMetrics` - Returns metrics for the run.
- `fn advance(self: &Self) -> f32` - Returns the advance for the run.
- `fn text_range(self: &Self) -> Range<usize>` - Returns the original text range for the run.
- `fn is_rtl(self: &Self) -> bool` - Returns `true` if the run has right-to-left directionality.
- `fn cluster_range(self: &Self) -> Range<usize>` - Returns the cluster range for the run.
- `fn len(self: &Self) -> usize` - Returns the number of clusters in the run.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the run is empty.
- `fn get(self: &Self, index: usize) -> Option<Cluster<'a, B>>` - Returns the cluster at the specified index.
- `fn clusters(self: &'a Self) -> impl Trait` - Returns an iterator over the clusters in logical order.
- `fn logical_to_visual(self: &Self, logical_index: usize) -> Option<usize>` - Returns the visual cluster index for the specified logical cluster index.
- `fn visual_to_logical(self: &Self, visual_index: usize) -> Option<usize>` - Returns the logical cluster index for the specified visual cluster index.
- `fn visual_clusters(self: &'a Self) -> impl Trait` - Returns an iterator over the clusters in visual order.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## parley::layout::run::RunMetrics

*Struct*

Metrics information for a run.

**Fields:**
- `ascent: f32` - Typographic ascent.
- `descent: f32` - Typographic descent.
- `leading: f32` - Typographic leading.
- `underline_offset: f32` - Offset of the top of underline decoration from the baseline.
- `underline_size: f32` - Thickness of the underline decoration.
- `strikethrough_offset: f32` - Offset of the top of strikethrough decoration from the baseline.
- `strikethrough_size: f32` - Thickness of the strikethrough decoration.
- `line_height: f32` - The line height
- `x_height: Option<f32>` - Distance from the baseline to the top of short lowercase letters.
- `cap_height: Option<f32>` - Distance from the baseline to the top of capital letters.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



