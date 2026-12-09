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
    pub spawned: bool,
}

pub struct BspScenePlugin;

impl Plugin for BspScenePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, spawn_scenes);
    }
}

fn spawn_scenes(
    mut commands: Commands,
    mut bsp_assets: ResMut<Assets<Bsp>>,
    mut meshes_assets: ResMut<Assets<Mesh>>,
    mut material_assets: ResMut<Assets<BspMaterial>>,
    mut bsps: Query<(Entity, &mut BspScene), Without<Mesh3d>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut images: ResMut<Assets<Image>>,
) {
    let empty_mesh = Mesh::new(default(), default());

    for (entity, mut bsp_scene) in bsps.iter_mut() {
        if !bsp_scene.spawned {
            if let Some(mut bsp) = bsp_assets.remove(&bsp_scene.data) {
                bsp_scene.spawned = true;

                for (mesh, material_parts) in &mut bsp.meshes {
                    let material = BspMaterial::new(
                        &mut buffers,
                        &mut images,
                        material_parts,
                        &mut bsp.textures,
                    );
                    let mesh = mem::replace(mesh, empty_mesh.clone());

                    commands.spawn((
                        Mesh3d(meshes_assets.add(mesh)),
                        MeshMaterial3d(material_assets.add(material)),
                    ));

                    break; // HACK only spawn first model (worldspawn)
                }
            }
        }
    }
}
