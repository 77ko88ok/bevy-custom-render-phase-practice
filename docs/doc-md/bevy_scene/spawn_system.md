**bevy_scene > spawn_system**

# Module: spawn_system

## Contents

**Traits**

- [`SpawnListSystem`](#spawnlistsystem) - Returns a system that spawns the given [`SceneList`]. This should generally only be added to
- [`SpawnSystem`](#spawnsystem) - Returns a system that spawns the given [`Scene`]. This should generally only be added to

---

## bevy_scene::spawn_system::SpawnListSystem

*Trait*

Returns a system that spawns the given [`SceneList`]. This should generally only be added to
schedules that run once, such as [`Startup`](bevy_app::Startup).

**Methods:**

- `spawn`: Returns a system that spawns the given [`SceneList`]. This should generally only be added to



## bevy_scene::spawn_system::SpawnSystem

*Trait*

Returns a system that spawns the given [`Scene`]. This should generally only be added to
schedules that run once, such as [`Startup`](bevy_app::Startup).

**Methods:**

- `spawn`: Returns a system that spawns the given [`Scene`]. This should generally only be added to



