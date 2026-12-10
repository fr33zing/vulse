use std::mem;

use crate::{Bsp, BspMaterial};

use bevy::{
    image::{ImageAddressMode, ImageFilterMode, ImageSamplerDescriptor},
    prelude::*,
    render::storage::ShaderBuffer,
};

#[derive(Component)]
pub struct BspScene {
    pub data: Handle<Bsp>,
    pub spawned: bool, // HACK
}

pub struct BspScenePlugin;

impl Plugin for BspScenePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, spawn_scenes);
    }
}

fn spawn_scenes(
    mut commands: Commands,
    bsp_assets: Res<Assets<Bsp>>,
    mut bsps: Query<(Entity, &mut BspScene), Without<Mesh3d>>,
) {
    for (entity, mut bsp_scene) in bsps.iter_mut() {
        if bsp_scene.spawned {
            continue;
        }
        let Some(bsp) = bsp_assets.get(&bsp_scene.data) else {
            continue;
        };

        bsp_scene.spawned = true;

        for (mesh, material) in bsp.meshes.clone() {
            commands.spawn((Mesh3d(mesh), MeshMaterial3d(material)));
        }
    }
}
