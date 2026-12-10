use std::mem;

use anyhow::{anyhow, ensure};
use bevy::{
    asset::RenderAssetUsages,
    color::palettes::css,
    prelude::*,
    render::{
        render_resource::{AsBindGroup, Extent3d, TextureDimension, TextureFormat},
        storage::ShaderBuffer,
    },
    shader::ShaderRef,
};

const MATERIAL_SHADER_ASSET_PATH: &str = "embedded://vulse_bsp/shader/bsp_material.wesl";

pub struct BspMaterialPlugin;

impl Plugin for BspMaterialPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<BspMaterial>::default());
    }
}

#[derive(Debug, Default)]
pub struct BspMaterialParts {
    pub texture_indices: Vec<u32>,
    pub texture_flags: Vec<u32>,
}

#[derive(Default, Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct BspMaterial {
    #[storage(0, read_only)]
    texture_indices: Handle<ShaderBuffer>,
    #[storage(1, read_only)]
    texture_flags: Handle<ShaderBuffer>,
    #[storage(2, read_only)]
    texture_id_to_matrix_id: Handle<ShaderBuffer>,

    #[sampler(3)]
    #[texture(4, dimension = "2d_array")]
    textures16: Handle<Image>,
    #[texture(5, dimension = "2d_array")]
    textures32: Handle<Image>,
    #[texture(6, dimension = "2d_array")]
    textures64: Handle<Image>,
    #[texture(7, dimension = "2d_array")]
    textures128: Handle<Image>,
    #[texture(8, dimension = "2d_array")]
    textures256: Handle<Image>,
}

impl Material for BspMaterial {
    fn fragment_shader() -> ShaderRef {
        MATERIAL_SHADER_ASSET_PATH.into()
    }

    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn enable_oit() -> bool {
        false
    }
}

impl BspMaterial {
    pub fn new(
        texture_indices: &Handle<ShaderBuffer>,
        texture_flags: &Handle<ShaderBuffer>,
        texture_id_to_matrix_id: &Handle<ShaderBuffer>,
        images: &[Handle<Image>],
    ) -> Self {
        Self {
            texture_indices: texture_indices.clone(),
            texture_flags: texture_indices.clone(),
            texture_id_to_matrix_id: texture_id_to_matrix_id.clone(),

            textures16: images[0].clone(),
            textures32: images[1].clone(),
            textures64: images[2].clone(),
            textures128: images[3].clone(),
            textures256: images[4].clone(),
        }
    }
}
