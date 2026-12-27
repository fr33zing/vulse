use std::mem;

use crate::{Bsp, BspMaterial};

use bevy::{
    image::{ImageAddressMode, ImageFilterMode, ImageSamplerDescriptor},
    pbr::{ExtendedMaterial, Lightmap},
    prelude::*,
    render::storage::ShaderBuffer,
};

#[derive(Component)]
pub struct BspScene {
    pub data: Handle<Bsp>,
    pub spawned: bool, // HACK
}

#[derive(Component)]
pub struct BspMesh;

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
    // mut temp_materials: ResMut<Assets<StandardMaterial>>,
    //mut materials: ResMut<Assets<ExtendedMaterial<StandardMaterial, BspMaterial>>>,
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
            commands.spawn((BspMesh, Mesh3d(mesh), MeshMaterial3d(material)));
            // commands.spawn((
            //     BspMesh,
            //     Mesh3d(mesh),
            //     MeshMaterial3d(temp_materials.add(StandardMaterial {
            //         lightmap_exposure: 250.0,
            //         ..default()
            //     })),
            // ));

            // break; // TODO
        }
    }
}
