**bevy_ecs > change_detection**

# Module: change_detection

## Contents

**Constants**

- [`CHECK_TICK_THRESHOLD`](#check_tick_threshold) - The (arbitrarily chosen) minimum number of world tick increments between `check_tick` scans.
- [`MAX_CHANGE_AGE`](#max_change_age) - The maximum change tick difference that won't overflow before the next `check_tick` scan.

---

## bevy_ecs::change_detection::CHECK_TICK_THRESHOLD

*Constant*: `u32`

The (arbitrarily chosen) minimum number of world tick increments between `check_tick` scans.

Change ticks can only be scanned when systems aren't running. Thus, if the threshold is `N`,
the maximum is `2 * N - 1` (i.e. the world ticks `N - 1` times, then `N` times).

If no change is older than `u32::MAX - (2 * N - 1)` following a scan, none of their ages can
overflow and cause false positives.



## bevy_ecs::change_detection::MAX_CHANGE_AGE

*Constant*: `u32`

The maximum change tick difference that won't overflow before the next `check_tick` scan.

Changes stop being detected once they become this old.



