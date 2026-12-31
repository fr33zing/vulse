use avian3d::{debug_render::PhysicsDebugPlugin, prelude::*, PhysicsPlugins};
use bevy::{
    app::ScheduleRunnerPlugin,
    asset::UnapprovedPathMode,
    camera::Hdr,
    camera_controller::free_camera::{FreeCamera, FreeCameraPlugin},
    image::{ImageAddressMode, ImageFilterMode, ImageSamplerDescriptor},
    light::{cluster::ClusterConfig, Atmosphere, SunDisk},
    prelude::*,
    render::{
        pipelined_rendering::PipelinedRenderingPlugin, render_resource::BlendState,
        storage::ShaderBuffer,
    },
    window::PresentMode,
};
use clap::Parser;

mod cli;
mod player;

use cli::Args;
use player::{Player, PlayerCamera, PlayerInputConfig, PlayerPlugin, PlayerWalkModMode};

fn main() {
    let args = Args::parse();
    let mut app = App::new();
    app.insert_resource(args);

    app.add_plugins(
        DefaultPlugins
            .set(AssetPlugin {
                unapproved_path_mode: UnapprovedPathMode::Allow,
                ..default()
            })
            .set(WindowPlugin {
                primary_window: Some(Window {
                    present_mode: PresentMode::AutoNoVsync,
                    ..default()
                }),
                ..default()
            })
            .set(ImagePlugin {
                default_sampler: ImageSamplerDescriptor {
                    mag_filter: ImageFilterMode::Nearest,
                    min_filter: ImageFilterMode::Linear,
                    address_mode_u: ImageAddressMode::Repeat,
                    address_mode_v: ImageAddressMode::Repeat,
                    ..default()
                },
                ..default()
            }),
    );

    app.add_plugins(vulse_bsp::BspPlugin);
    app.add_plugins(PhysicsPlugins::default());
    app.add_plugins(FreeCameraPlugin);

    app.add_systems(PostStartup, (setup_lights, setup_world, setup_freecam));
    app.add_systems(Update, update_lights);

    //app.add_plugins(PlayerPlugin);
    //app.add_systems(Startup, setup_player);

    app.run();
}

fn setup_lights(mut commands: Commands, mut ambient_light: ResMut<GlobalAmbientLight>) {
    //ambient_light.color = Color::WHITE;
    //ambient_light.brightness = 0.0;
}

fn update_lights(
    time: Res<Time>,
    mut directional_light: Single<&mut Transform, With<DirectionalLight>>,
) {
    let time = time.elapsed_secs() / 2.0;
    directional_light.translation = Vec3::new(time.sin(), 3.0, time.cos());
    directional_light.look_at(Vec3::ZERO, Vec3::Y);
}

fn setup_world(
    mut commands: Commands,
    args: Res<Args>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut asset_server: ResMut<AssetServer>,
) {
    let Some(ref map) = args.map else {
        return;
    };
    let Ok(map) = map.clone().into_string() else {
        return;
    };

    let bsp: Handle<vulse_bsp::Bsp> = asset_server.load(map);
    commands.spawn(vulse_bsp::BspScene {
        data: bsp,
        spawned: false,
    });
}

fn setup_freecam(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let sphere = commands
        .spawn((
            Transform::from_translation(Vec3::Z * -4.0),
            Mesh3d(meshes.add(Sphere::default())),
            MeshMaterial3d(materials.add(StandardMaterial::default())),
        ))
        .id();

    let camera = commands
        .spawn((
            Msaa::Off,
            Camera3d::default(),
            Transform::from_xyz(0.0, 1.0, 0.0).looking_to(Vec3::Z, Vec3::Y),
            FreeCamera {
                sensitivity: 0.2,
                friction: 25.0,
                walk_speed: 10.0,
                run_speed: 30.0,
                ..default()
            },
            Projection::Perspective(PerspectiveProjection {
                fov: 54f32.to_radians(),
                ..default()
            }),
            Camera {
                output_mode: bevy::camera::CameraOutputMode::Write {
                    blend_state: Some(BlendState::REPLACE),
                    clear_color: ClearColorConfig::Default,
                },
                ..default()
            },
        ))
        .id();

    commands.entity(camera).add_child(sphere);
}
