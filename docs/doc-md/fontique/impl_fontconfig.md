**fontique > impl_fontconfig**

# Module: impl_fontconfig

## Contents

**Traits**

- [`FromFontconfig`](#fromfontconfig) - Conversion from Fontconfig numeric values.

---

## fontique::impl_fontconfig::FromFontconfig

*Trait*

Conversion from Fontconfig numeric values.

This is intentionally kept in `fontique` (rather than `parlance`) because it is a
Fontconfig-specific mapping.

The numeric values used by these conversions are based on the `fonts.conf` documentation:
<https://www.freedesktop.org/software/fontconfig/fontconfig-user.html>.

**Methods:**

- `from_fontconfig`: Creates a value from the corresponding Fontconfig numeric representation.



