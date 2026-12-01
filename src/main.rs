use bevy_custom_render_phase_practice::*;

mod world_setup;
use world_setup::world_setup;

mod custom_render_phase;
use custom_render_phase::MeshStencilPhasePluginl;

fn main() {
    App::new()
    .add_plugins(
        (
            DefaultPlugins,
            MeshStencilPhasePlugin
        )
    )
    .add_systems(Startup, world_setup)
    .run();
}

