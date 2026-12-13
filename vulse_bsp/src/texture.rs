use std::mem;

use anyhow::ensure;
use bevy::{
    asset::RenderAssetUsages,
    image::Image,
    math::{UVec2, Vec2},
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

const ARRAY_TEXTURE_HEIGHT: u32 = 2u32.pow(13);
const MIN_EXPONENT: usize = 4;
const MAX_EXPONENT: usize = 8;
const COLUMNS: usize = MAX_EXPONENT - MIN_EXPONENT + 1;
const MIN_WIDTH: u32 = 2u32.pow(MIN_EXPONENT as u32);
const MAX_WIDTH: u32 = 2u32.pow(MAX_EXPONENT as u32);
const PIXEL_SIZE: usize = 4;
const TEXTURE_FORMAT: TextureFormat = TextureFormat::Rgba8Unorm;

#[derive(Debug, Default, Clone)]
pub struct TextureArray {
    data: Vec<u8>,
    textures: Vec<(String, u32)>, // (name, id)
}

#[derive(Debug, Clone)]
pub struct TextureMatrix {
    pub columns: [TextureArray; COLUMNS],
    pub ids: Vec<UVec2>,
    pub uv_scales: Vec<Vec2>,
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
            uv_scales: Vec::new(),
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

    fn associate(&mut self, id: usize, matrix_pos: UVec2, uv_scale: Vec2) {
        const ALLOCATE_EXTRA: usize = 8;
        if id >= self.ids.len() {
            self.ids.resize(id + ALLOCATE_EXTRA, UVec2::ZERO);
            self.uv_scales.resize(id + ALLOCATE_EXTRA, Vec2::ZERO);
        }
        self.ids[id] = matrix_pos;
        self.uv_scales[id] = uv_scale;
    }

    pub fn record_missing(&mut self, id: usize, size: u32) {
        let column = Self::column(size);
        self.associate(id, UVec2::new(column as u32, 0), Vec2::ONE);
    }

    pub fn insert(&mut self, id: usize, width: usize, height: usize, mut texture: Vec<u8>) {
        let mut uv_scale = Vec2::ONE;
        let mut size = width.max(height);

        if size > 256 {
            return;
        }

        if width != height || !size.is_power_of_two() {
            let from_size = size;
            size = size.next_power_of_two();
            uv_scale = Vec2::new(width as f32, height as f32) / size as f32;

            texture = (0..size * size)
                .flat_map(|to_i| {
                    let (to_x, to_y) = (to_i % size, to_i / size);
                    let (from_x, from_y) = (to_x % width, to_y % height);
                    let from_i = ((from_x + width * from_y) * 4) as usize;
                    [
                        texture[from_i],
                        texture[from_i + 1],
                        texture[from_i + 2],
                        255,
                    ]
                })
                .collect();
        }

        let column = Self::column(size as u32);
        let bytes_per_texture = size.pow(2) as usize * PIXEL_SIZE;
        let texture_array = &mut self.columns[column as usize];
        let row = (texture_array.data.len() / bytes_per_texture) as u32;

        texture_array.data.append(&mut texture);
        self.associate(id, UVec2::new(column, row), uv_scale);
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
