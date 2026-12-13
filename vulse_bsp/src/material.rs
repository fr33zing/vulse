use std::{mem, num::NonZero, prelude::v1::Result};

use anyhow::{anyhow, ensure};
use bevy::{
    asset::RenderAssetUsages,
    color::palettes::css,
    ecs::system::{lifetimeless::SRes, SystemParamItem},
    material::{
        descriptor::{BindGroupLayoutDescriptor, RenderPipelineDescriptor},
        specialize::SpecializedMeshPipelineError,
    },
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::{
        material_bind_groups::FallbackBuffer,
        render_asset::RenderAssets,
        render_resource::{
            binding_types::*, AsBindGroup, AsBindGroupError, BindGroupBuilder, BindGroupEntries,
            BindGroupEntry, BindGroupLayout, BindGroupLayoutEntries, BindGroupLayoutEntry,
            BindingResource, BindingResources, BindlessSlabResourceLimit, BufferBinding, Extent3d,
            Face::Back, OwnedBindingResource, PipelineCache, PreparedBindGroup, SamplerBindingType,
            ShaderStages, TextureDimension, TextureFormat, TextureSampleType, TextureView,
        },
        renderer::RenderDevice,
        storage::{GpuShaderBuffer, ShaderBuffer},
        texture::{FallbackImage, GpuImage},
    },
    shader::ShaderRef,
};
use qbsp::data::texture::BspSurfaceFlags;

const MATERIAL_SHADER_ASSET_PATH: &str = "embedded://vulse_bsp/shader/bsp_material.wesl";
const MAX_TEXTURE_COUNT: usize = 16;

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

#[derive(Default, Asset, TypePath, Debug, Clone)]
pub struct BspMaterial {
    texture_indices: Handle<ShaderBuffer>,
    texture_flags: Handle<ShaderBuffer>,
    special_texture_kinds: Handle<ShaderBuffer>,
    texture_id_to_matrix_id: Handle<ShaderBuffer>,
    texture_id_to_uv_scale: Handle<ShaderBuffer>,
    textures: Vec<Handle<Image>>,
}

impl AsBindGroup for BspMaterial {
    type Data = ();
    type Param = (SRes<RenderAssets<GpuImage>>, SRes<FallbackImage>);

    fn label() -> &'static str {
        "bsp_material_bind_group"
    }

    fn bind_group_data(&self) -> Self::Data {
        ()
    }

    fn as_bind_group(
        &self,
        layout: &BindGroupLayoutDescriptor,
        render_device: &RenderDevice,
        pipeline_cache: &PipelineCache,
        _: &FallbackBuffer,
        shader_buffer_assets: &RenderAssets<GpuShaderBuffer>,
        param: &mut SystemParamItem<'_, '_, Self::Param>,
    ) -> Result<PreparedBindGroup, AsBindGroupError> {
        let (image_assets, fallback_image) = param;

        let buffer_handles = [
            self.texture_indices.clone(),
            self.texture_flags.clone(),
            self.special_texture_kinds.clone(),
            self.texture_id_to_matrix_id.clone(),
            self.texture_id_to_uv_scale.clone(),
        ];

        let mut buffers = vec![];
        for handle in buffer_handles {
            match shader_buffer_assets.get(&handle) {
                Some(buffer) => buffers.push(buffer),
                None => return Err(AsBindGroupError::RetryNextUpdate),
            }
        }

        let mut images = vec![];
        for handle in self.textures.iter().take(MAX_TEXTURE_COUNT) {
            match image_assets.get(handle) {
                Some(image) => images.push(image),
                None => return Err(AsBindGroupError::RetryNextUpdate),
            }
        }

        let fallback_image = &fallback_image.d2_array;
        let textures = vec![&fallback_image.texture_view; MAX_TEXTURE_COUNT];

        let mut textures: Vec<_> = textures.into_iter().map(|texture| &**texture).collect();

        for (id, image) in images.into_iter().enumerate() {
            textures[id] = &image.texture_view;
        }

        let buffer_bindings: Vec<_> = buffers
            .into_iter()
            .map(|b| BufferBinding {
                buffer: &b.buffer,
                offset: 0,
                size: None,
            })
            .collect();

        let bind_group = render_device.create_bind_group(
            Self::label(),
            &pipeline_cache.get_bind_group_layout(layout),
            &BindGroupEntries::sequential((
                buffer_bindings[0].clone(),
                buffer_bindings[1].clone(),
                buffer_bindings[2].clone(),
                buffer_bindings[3].clone(),
                buffer_bindings[4].clone(),
                &fallback_image.sampler,
                &textures[..],
            )),
        );

        Ok(PreparedBindGroup {
            bindings: BindingResources(vec![]), // TODO WHY EMPTY
            bind_group,
        })
    }

    fn bind_group_layout_entries(
        render_device: &RenderDevice,
        force_no_bindless: bool,
    ) -> Vec<BindGroupLayoutEntry>
    where
        Self: Sized,
    {
        BindGroupLayoutEntries::with_indices(
            ShaderStages::FRAGMENT,
            (
                (0, storage_buffer_read_only::<u32>(false)),
                (1, storage_buffer_read_only::<u32>(false)),
                (2, storage_buffer_read_only::<u32>(false)),
                (3, storage_buffer_read_only::<UVec2>(false)),
                (4, storage_buffer_read_only::<Vec2>(false)),
                (5, sampler(SamplerBindingType::Filtering)),
                (
                    6,
                    texture_2d_array(TextureSampleType::Float { filterable: true })
                        .count(NonZero::<u32>::new(MAX_TEXTURE_COUNT as u32).unwrap()),
                ),
            ),
        )
        .to_vec()
    }

    fn build_bind_group(
        &self,
        _layout: &BindGroupLayout,
        _render_device: &RenderDevice,
        _param: &mut SystemParamItem<'_, '_, Self::Param>,
        _force_no_bindless: bool,
        _output: &mut BindGroupBuilder,
    ) -> Result<(), AsBindGroupError> {
        Err(AsBindGroupError::CreateBindGroupDirectly)
    }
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

            textures: images.to_vec(),
        }
    }
}
