**swash > font**

# Module: font

## Contents

**Structs**

- [`FontDataRef`](#fontdataref) - Reference to the content of a font file.
- [`FontRef`](#fontref) - Reference to a font.
- [`Fonts`](#fonts) - Iterator over a collection of fonts.

**Traits**

- [`TableProvider`](#tableprovider) - Source that can provide table data by tag.

---

## swash::font::FontDataRef

*Struct*

Reference to the content of a font file.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(data: &'a [u8]) -> Option<Self>` - Creates font data from the specified bytes. Returns `None` if the bytes
- `fn is_collection(self: &Self) -> bool` - Returns true if the data represents a font collection.
- `fn data(self: &Self) -> &'a [u8]` - Returns the underlying data.
- `fn len(self: &Self) -> usize` - Returns the number of available fonts.
- `fn is_empty(self: &Self) -> bool` - Returns true if there are no available fonts.
- `fn get(self: &Self, index: usize) -> Option<FontRef<'a>>` - Returns the font at the specified index.
- `fn fonts(self: &Self) -> Fonts<'a>` - Returns an iterator over the available fonts.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`



## swash::font::FontRef

*Struct*

Reference to a font.

This struct encapsulates the data required to access font resources and
uniquely identify the font in various caches. Font files can be organized
into collections of multiple fonts, so along with a reference to the actual
content of the file, we also store a byte offset to the header of the
selected font (although most fonts are not collections so this is almost always
zero). Note that internal references in the font are stored relative to the
base of the file, so the entire file must be kept in memory and it is an error
to slice the data at the offset.

# Getting started
As a primer, let's write a function to read a font file, construct a font reference
and print the [`Attributes`](super::Attributes) and all of the associated
[`LocalizedString`](super::LocalizedString)s (including names, copyright information
and other metadata).

```
fn print_localized_strings(font_path: &str) -> Option<()> {
    use swash::FontRef;
    // Read the full font file
    let font_data = std::fs::read(font_path).ok()?;
    // Create a font reference for the first font in the file
    let font = FontRef::from_index(&font_data, 0)?;
    // Print the font attributes (stretch, weight and style)
    println!("{}", font.attributes());
    // Iterate through the localized strings
    for string in font.localized_strings() {
        // Print the string identifier and the actual value
        println!("[{:?}] {}", string.id(), string.to_string());
    }
    Some(())
}
```

# Owning your fonts
The [`FontRef`] struct is designed to be agnostic with regard to the font management
policy of higher level crates and applications, and as such, contains borrowed
data and is intended to be used as a transient resource. If you're using this
library, you'll likely want to create your own type to represent a font.
Regardless of the complexity of your management strategy, the basic pattern remains
the same, so we'll build a simple `Font` struct here that can load fonts from a
file using a basic `Vec<u8>` as a backing store.
```
use swash::{Attributes, CacheKey, Charmap, FontRef};

pub struct Font {
    // Full content of the font file
    data: Vec<u8>,
    // Offset to the table directory
    offset: u32,
    // Cache key
    key: CacheKey,
}

impl Font {
    pub fn from_file(path: &str, index: usize) -> Option<Self> {
        // Read the full font file
        let data = std::fs::read(path).ok()?;
        // Create a temporary font reference for the first font in the file.
        // This will do some basic validation, compute the necessary offset
        // and generate a fresh cache key for us.
        let font = FontRef::from_index(&data, index)?;
        let (offset, key) = (font.offset, font.key);
        // Return our struct with the original file data and copies of the
        // offset and key from the font reference
        Some(Self { data, offset, key })
    }

    // As a convenience, you may want to forward some methods.
    pub fn attributes(&self) -> Attributes {
        self.as_ref().attributes()
    }

    pub fn charmap(&self) -> Charmap {
        self.as_ref().charmap()
    }

    // Create the transient font reference for accessing this crate's
    // functionality.
    pub fn as_ref(&self) -> FontRef {
        // Note that you'll want to initialize the struct directly here as
        // using any of the FontRef constructors will generate a new key which,
        // while completely safe, will nullify the performance optimizations of
        // the caching mechanisms used in this crate.
        FontRef {
            data: &self.data,
            offset: self.offset,
            key: self.key
        }
    }
}
```
In the example above, it's trivial to replace the `Vec<u8>` with an
`Rc<Vec<u8>>` for a reference counted version or an `Arc<Vec<u8>>` for fonts
that are shareable across threads. You may also consider memory mapping
your font data, particularly for larger fonts (hello Apple Color Emoji!).


**Generic Parameters:**
- 'a

**Fields:**
- `data: &'a [u8]` - Full content of a file containing the font.
- `offset: u32` - Offset to the table directory of the font.
- `key: super::cache::CacheKey` - Key for identifying a font in various caches.

**Methods:**

- `fn attributes(self: &Self) -> Attributes` - Returns the primary attributes for the font.
- `fn localized_strings(self: &Self) -> LocalizedStrings<'a>` - Returns an iterator over the localized strings for the font.
- `fn variations(self: &Self) -> Variations<'a>` - Returns an iterator over the variations for the font.
- `fn instances(self: &Self) -> Instances<'a>` - Returns an iterator over the named instances for the font.
- `fn writing_systems(self: &Self) -> WritingSystems<'a>` - Returns an iterator over writing systems supported by the font.
- `fn features(self: &Self) -> Features<'a>` - Returns an iterator over the features supported by a font.
- `fn metrics(self: &Self, coords: &'a [NormalizedCoord]) -> Metrics` - Returns metrics for the font and the specified normalized variation
- `fn glyph_metrics(self: &Self, coords: &'a [NormalizedCoord]) -> GlyphMetrics<'a>` - Returns glyph metrics for the font and the specified normalized
- `fn charmap(self: &Self) -> Charmap<'a>` - Returns the character map for the font.
- `fn color_palettes(self: &Self) -> ColorPalettes<'a>` - Returns an iterator over the color palettes for the font.
- `fn alpha_strikes(self: &Self) -> BitmapStrikes<'a>` - Returns an iterator over the alpha bitmap strikes for the font.
- `fn color_strikes(self: &Self) -> BitmapStrikes<'a>` - Returns an iterator over the color bitmap strikes for the font.
- `fn table(self: &Self, tag: Tag) -> Option<&'a [u8]>` - Returns the table data for the specified tag.
- `fn from_index(data: &'a [u8], index: usize) -> Option<Self>` - Creates a new font from the specified font data and the index of the
- `fn from_offset(data: &'a [u8], offset: u32) -> Option<Self>` - Creates a new font from the specified font data and offset to the

**Traits:** Copy

**Trait Implementations:**

- **TableProvider**
  - `fn table_by_tag(self: &Self, tag: Tag) -> Option<&[u8]>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## swash::font::Fonts

*Struct*

Iterator over a collection of fonts.

**Generic Parameters:**
- 'a

**Trait Implementations:**

- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Iterator**
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## swash::font::TableProvider

*Trait*

Source that can provide table data by tag.

**Methods:**

- `table_by_tag`: Returns the table for the specified tag.



