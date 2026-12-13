use std::mem;

use anyhow::{anyhow, ensure};
use bevy::{
    asset::RenderAssetUsages,
    color::palettes::css,
    material::{descriptor::RenderPipelineDescriptor, specialize::SpecializedMeshPipelineError},
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::{
        render_resource::{AsBindGroup, Extent3d, Face::Back, TextureDimension, TextureFormat},
        storage::ShaderBuffer,
    },
    shader::ShaderRef,
};
use qbsp::data::texture::BspSurfaceFlags;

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
    pub special_texture_kinds: Vec<u32>,
}

// TODO pack texture flags and special texture kind?

#[derive(Default, Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct BspMaterial {
    #[storage(0, read_only)]
    texture_indices: Handle<ShaderBuffer>,
    #[storage(1, read_only)]
    texture_flags: Handle<ShaderBuffer>,
    #[storage(2, read_only)]
    special_texture_kinds: Handle<ShaderBuffer>,
    #[storage(3, read_only)]
    texture_id_to_matrix_id: Handle<ShaderBuffer>,
    #[storage(4, read_only)]
    texture_id_to_uv_scale: Handle<ShaderBuffer>,

    #[sampler(5)]
    #[texture(6, dimension = "2d_array")]
    textures16: Handle<Image>,
    #[texture(7, dimension = "2d_array")]
    textures32: Handle<Image>,
    #[texture(8, dimension = "2d_array")]
    textures64: Handle<Image>,
    #[texture(9, dimension = "2d_array")]
    textures128: Handle<Image>,
    #[texture(10, dimension = "2d_array")]
    textures256: Handle<Image>,

    #[sampler(11)]
    #[texture(12, dimension = "2d_array")]
    lightmaps: Handle<Image>,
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

    fn specialize(
        pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = Some(Back);

        Ok(())
    }
}

impl BspMaterial {
    pub fn new(
        texture_indices: &Handle<ShaderBuffer>,
        texture_flags: &Handle<ShaderBuffer>,
        special_texture_kinds: &Handle<ShaderBuffer>,
        texture_id_to_matrix_id: &Handle<ShaderBuffer>,
        texture_id_to_uv_scale: &Handle<ShaderBuffer>,
        images: &[Handle<Image>],
        lightmaps: &Handle<Image>,
    ) -> Self {
        Self {
            texture_indices: texture_indices.clone(),
            texture_flags: texture_flags.clone(),
            special_texture_kinds: special_texture_kinds.clone(),
            texture_id_to_matrix_id: texture_id_to_matrix_id.clone(),
            texture_id_to_uv_scale: texture_id_to_uv_scale.clone(),

            textures16: images[0].clone(),
            textures32: images[1].clone(),
            textures64: images[2].clone(),
            textures128: images[3].clone(),
            textures256: images[4].clone(),

            lightmaps: lightmaps.clone(),
        }
    }
}
