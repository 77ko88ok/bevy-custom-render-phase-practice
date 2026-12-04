**bevy_light > light_consts > lumens**

# Module: light_consts::lumens

## Contents

**Constants**

- [`LUMENS_PER_HALOGEN_WATTS`](#lumens_per_halogen_watts) - The conversion factor used to determine how many lumens a typical halogen light of a given wattage produces.
- [`LUMENS_PER_INCANDESCENT_WATTS`](#lumens_per_incandescent_watts) - The conversion factor used to determine how many lumens a typical incandescent light of a given wattage produces.
- [`LUMENS_PER_LED_WATTS`](#lumens_per_led_watts) - The conversion factor used to determine how many lumens a typical LED light of a given wattage produces.
- [`VERY_LARGE_CINEMA_LIGHT`](#very_large_cinema_light) - 1,000,000 lumens is a very large "cinema light" capable of registering brightly at Bevy's

---

## bevy_light::light_consts::lumens::LUMENS_PER_HALOGEN_WATTS

*Constant*: `f32`

The conversion factor used to determine how many lumens a typical halogen light of a given wattage produces.



## bevy_light::light_consts::lumens::LUMENS_PER_INCANDESCENT_WATTS

*Constant*: `f32`

The conversion factor used to determine how many lumens a typical incandescent light of a given wattage produces.



## bevy_light::light_consts::lumens::LUMENS_PER_LED_WATTS

*Constant*: `f32`

The conversion factor used to determine how many lumens a typical LED light of a given wattage produces.



## bevy_light::light_consts::lumens::VERY_LARGE_CINEMA_LIGHT

*Constant*: `f32`

1,000,000 lumens is a very large "cinema light" capable of registering brightly at Bevy's
default [`bevy_camera::Exposure::BLENDER`] exposure level. For "indoor lighting" with a lower exposure,
this would be way too bright.



