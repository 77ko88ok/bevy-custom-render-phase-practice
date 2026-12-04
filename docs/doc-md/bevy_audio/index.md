# bevy_audio

Audio support for the game engine Bevy

```no_run
# use bevy_ecs::prelude::*;
# use bevy_audio::{AudioPlayer, AudioPlugin, AudioSource, PlaybackSettings};
# use bevy_asset::{AssetPlugin, AssetServer};
# use bevy_app::{App, AppExit, NoopPluginGroup as MinimalPlugins, Startup};
fn main() {
   App::new()
        .add_plugins((MinimalPlugins, AssetPlugin::default(), AudioPlugin::default()))
        .add_systems(Startup, play_background_audio)
        .run();
}

fn play_background_audio(asset_server: Res<AssetServer>, mut commands: Commands) {
    commands.spawn((
        AudioPlayer::new(asset_server.load("background_audio.ogg")),
        PlaybackSettings::LOOP,
    ));
}
```

## Modules

### [`bevy_audio`](bevy_audio.md)

*1 module, 1 struct*

### [`audio`](audio.md)

*1 enum, 6 structs*

### [`audio_source`](audio_source.md)

*2 structs, 2 traits*

### [`pitch`](pitch.md)

*1 struct*

### [`sinks`](sinks.md)

*1 trait, 2 structs*

### [`volume`](volume.md)

*1 enum, 1 struct*

