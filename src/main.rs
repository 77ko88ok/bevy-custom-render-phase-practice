
use bevy_custom_render_phase_practice::*;

const SHADER_ASSET_PATH: &str = "shaders/custom_stencil.wesl";

fn main() {
    App::new()
    .add_plugins(
        (
            DefaultPlugins,
            MeshStencilPhasePlugin
        )
    )
    .add_systems(Startup, setup)
    .run();
}

fn setup (
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StanderdMaterial>>,
) {
    // 床メッシュ　円形　カスタムパスに含めない
    commands.spawn(
        (
            Mesh3d(meshes.add(Circle::new(4.0))),
            MeshMaterial3d(materials.add(Color::WHITE)),
            Transform::from_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
        )
    );

    // 立方体メッシュ　カスタムパスに含める
    commands.spawn(
        (
            Mesh3d(meshes.add(Cuboid::new(1.0,1.0,1.0))),
            MeshMaterial3d(materials.add(Color::srgb_u8(124,144,255))),
            Transform::from_xyz(0.0,0.5,0.0),
            DrawStencil, // カスタムパスで描画する
        )
    );

    // 球体メッシュ　カスタムパスに含める
    commands.spawn(
        (
            Mesh3d(
                meshes.add(
                    Sphere::new(0.5)
                    //圧縮頂点属性を試す
                    .mesh()
                    .build()
                    .compressed_mesh(&MeshCompressionArgs::regular()) 
                    .unwrap()
                )
            ),
            MeshMaterial3d(materials.add(Color::srgb_u8(124,255,144))),
            Transform::from_xyz(2.0,0.5,0.0),
            DrawStencil,
        )
    );

    // ポイントライトの配置
    commands.spawn(
        (
            PointLight {
                shadow_maps_enabled: true,
                ..default()
            },
            Transform::from_xyz(4.0, 8.0, 4.0)
        )
    );

    // 3Dカメラの配置
    commands.spawn(
        (
            Camera3d::default(),
            Transform::from_xyz(-2.0, 4.5, 9.0)
            .looking_at(Vec3::ZERO, Vec3::Y),
            //軽量化のためMSAAを無効か
            Msaa::Off,
        )
    );

}