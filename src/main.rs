use bevy_custom_render_phase_practice::*;

mod world_setup;
use world_setup::world_setup;

mod stencil_pipeline;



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

