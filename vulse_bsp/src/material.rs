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

const MATERIAL_SHADER_ASSET_PATH: &str = "embedded://vulse_bsp/bsp_material.wesl";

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
        buffers: &mut ResMut<Assets<ShaderBuffer>>,
        images: &mut ResMut<Assets<Image>>,
        parts: &mut BspMaterialParts,
        textures: &mut TextureMatrix,
    ) -> Self {
        Self::try_new(buffers, images, parts, textures).expect("fuck")
    }

    pub fn try_new(
        buffers: &mut ResMut<Assets<ShaderBuffer>>,
        images: &mut ResMut<Assets<Image>>,
        parts: &mut BspMaterialParts,
        textures: &mut TextureMatrix,
    ) -> anyhow::Result<Self> {
        let mut result = textures.finalize();

        Ok(Self {
            texture_indices: buffers.add(ShaderBuffer::from(mem::take(&mut parts.texture_indices))),
            texture_flags: buffers.add(ShaderBuffer::from(mem::take(&mut parts.texture_flags))),
            texture_id_to_matrix_id: buffers.add(ShaderBuffer::from(textures.ids.clone())),

            textures256: images.add(result.pop().unwrap()),
            textures128: images.add(result.pop().unwrap()),
            textures64: images.add(result.pop().unwrap()),
            textures32: images.add(result.pop().unwrap()),
            textures16: images.add(result.pop().unwrap()),
        })
    }
}

//
// Texture Matrix
//

const ARRAY_TEXTURE_HEIGHT: u32 = 2u32.pow(13);
const MIN_EXPONENT: usize = 4;
const MAX_EXPONENT: usize = 8;
const COLUMNS: usize = MAX_EXPONENT - MIN_EXPONENT + 1;
const MIN_WIDTH: u32 = 2u32.pow(MIN_EXPONENT as u32);
const MAX_WIDTH: u32 = 2u32.pow(MAX_EXPONENT as u32);
const PIXEL_SIZE: usize = 4;
const TEXTURE_FORMAT: TextureFormat = TextureFormat::Rgba8Unorm;

#[derive(Debug, Default)]
pub struct TextureArray {
    data: Vec<u8>,
    textures: Vec<(String, u32)>, // (name, id)
}

#[derive(Debug)]
pub struct TextureMatrix {
    pub columns: [TextureArray; COLUMNS],
    pub ids: Vec<UVec2>,
}

impl Default for TextureMatrix {
    fn default() -> Self {
        let mut this = Self {
            columns: [const {
                TextureArray {
                    data: Vec::new(),
                    textures: Vec::new(),
                }
            }; COLUMNS],
            ids: Vec::new(),
        };

        let pixels = [255, 0, 255, 255, 20, 20, 20, 255];
        for i in 0..=(MAX_EXPONENT - MIN_EXPONENT) {
            let width = 2usize.pow((MIN_EXPONENT + i) as u32);
            let count = width.pow(2) / (pixels.len() / PIXEL_SIZE);
            this.columns[i].data.append(&mut pixels.repeat(count));
        }

        this
    }
}

impl TextureMatrix {
    pub const MISSING: UVec2 = UVec2::new(6 - MIN_EXPONENT as u32, 0);

    fn column(size: u32) -> u32 {
        assert!(size.is_power_of_two());
        let exponent = size.trailing_zeros();
        exponent - MIN_EXPONENT as u32
    }

    fn associate(&mut self, id: usize, matrix_pos: UVec2) {
        const ALLOCATE_EXTRA: usize = 8;
        if id >= self.ids.len() {
            self.ids.resize(id + ALLOCATE_EXTRA, UVec2::ZERO);
        }
        self.ids[id] = matrix_pos;
    }

    pub fn record_missing(&mut self, id: usize, size: u32) {
        let column = Self::column(size);
        self.associate(id, UVec2::new(column as u32, 0));
    }

    pub fn insert(&mut self, id: usize, size: u32, mut texture: Vec<u8>) {
        let column = Self::column(size);
        let bytes_per_texture = size.pow(2) * PIXEL_SIZE as u32;
        let texture_array = &mut self.columns[column as usize];
        let row = texture_array.data.len() as u32 / bytes_per_texture;

        texture.resize(bytes_per_texture as usize, 0);
        texture_array.data.append(&mut texture);
        self.associate(id, UVec2::new(column, row));
    }

    pub fn finalize(&mut self) -> Vec<Image> {
        self.columns
            .iter_mut()
            .enumerate()
            .map(|(i, texture_array)| {
                let width = 2u32.pow((MIN_EXPONENT + i) as u32);
                let mut data = mem::take(&mut texture_array.data);
                let mut height = data.len() as u32 / PIXEL_SIZE as u32 / width;
                let mut layers = height / width;

                if layers < 2 {
                    height = width * 2;
                    let mut extra =
                        vec![0u8; width.pow(2) as usize * (2 - layers) as usize * PIXEL_SIZE];
                    data.append(&mut extra);
                    layers = 2;
                }

                let mut image = Image::new(
                    Extent3d {
                        width,
                        height,
                        depth_or_array_layers: 1,
                    },
                    TextureDimension::D2,
                    data,
                    TEXTURE_FORMAT,
                    RenderAssetUsages::default(),
                );

                image
                    .reinterpret_stacked_2d_as_array(layers)
                    .expect(&format!(
                        "reinterpretation failed ({width}x{height} -> {width}x{width}x{layers})"
                    ));

                image
            })
            .collect::<Vec<_>>()
    }
}
