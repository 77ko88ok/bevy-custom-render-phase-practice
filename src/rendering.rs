use bevy_custom_render_phase_practice::*;
// use bevy::prelude::*;

const SHADER_ASSET_PATH: &str = "shaders/custom_stencil.wesl";

#[derive(Component, ExtractComponent, Clone, Copy, Default)]
#[extract_app(RenderApp)]
pub struct DrawStencil;

#[derive(Resource)]
struct StencilPipeline {
    mesh_pipeline: MeshPipeline,
    shader_handle: Handle<Shader>,
}

fn init_stencil_pipeline(
    mut commands: Commands,
    mesh_pipeline: Res<MeshPipeline>,
    asset_server: Res<AssetServer>,
) {
    commands.insert_resource(
        StencilPipeline {
            mesh_pipeline: mesh_pipeline.clone(),
            shader_handle: asset_server.load(SHADER_ASSET_PATH),
        }
    );
}

pub struct MeshStencilPhasePlugin;
impl Plugin for MeshStencilPhasePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(
            (
                ExtractComponentPlugin::<DrawStencil>::default(),
                SortedRenderPhasePlugin::<Stencil3d, MeshPipeline>::new(RenderDebugFlags::default()),
            )
        );

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };

        render_app.init_resource::<SpecializedMeshPipelines<StencilPipeline>>()
        .init_resource::<DrawFunctions<Stencil3d>>()
        .add_render_command::<Stencil3d, DrawMesh3dStencil>()
        .init_resource::<ViewSortedRenderPhases<Stencil3d>>()
        .init_resource::<PendingCustomMeshQueues>()
        .add_systems(
            RenderStartup,
            init_stencil_pipeline.after(MeshPipelineSystems)
        )
        .add_systems(ExtractSchedule, extract_camera_phases)
        .add_systems(
            Render,
            (
                queue_custom_meshes.in_set(RenderSystems::QueueMeshes),
                sort_phase_system::<Stencil3d>.in_set(RenderSystems::PhaseSort),
                batch_and_prepare_sorted_render_phase::<Stencil3d, StencilPipeline>.in_set(RenderSystems::PrepareResources),
            ),
        )
        .add_systems(
            Core3d,
            custom_draw_system.after(main_opaque_pass_3d).in_set(Core3dSystems::MainPass),
        );

    }
}


