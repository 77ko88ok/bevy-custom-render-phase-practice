**rodio > source > crossfade**

# Module: source::crossfade

## Contents

**Type Aliases**

- [`Crossfade`](#crossfade) - Mixes one sound fading out with another sound fading in for the given

---

## rodio::source::crossfade::Crossfade

*Type Alias*: `crate::source::Mix<crate::source::TakeDuration<I1>, crate::source::FadeIn<crate::source::TakeDuration<I2>>>`

Mixes one sound fading out with another sound fading in for the given
duration.

Only the crossfaded portion (beginning of fadeout, beginning of fadein) is
covered.



