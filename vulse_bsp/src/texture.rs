use std::{collections::BTreeMap, mem};

use anyhow::ensure;
use bevy::{
    asset::RenderAssetUsages,
    image::Image,
    math::{UVec2, Vec2},
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

const ARRAY_TEXTURE_HEIGHT: u32 = 2u32.pow(13);
const PIXEL_SIZE: usize = 4;
const TEXTURE_FORMAT: TextureFormat = TextureFormat::Rgba8Unorm;

#[derive(Debug, Default, Clone)]
pub struct TextureArray {
    data: Vec<u8>,
    textures: Vec<(String, u32)>, // (name, id)
}

#[derive(Debug, Default, Clone)]
pub struct TextureMatrix {
    pub size_to_column: BTreeMap<TextureSize, usize>,
    pub columns: Vec<TextureArray>,
    pub ids: Vec<UVec2>,
}

pub type TextureSize = (u32, u32);

impl TextureMatrix {
    fn get_or_create_column(&mut self, size: &TextureSize) -> (usize, &mut TextureArray) {
        if let Some(index) = self.size_to_column.get(size) {
            (*index, &mut self.columns[*index])
        } else {
            let index = self.columns.len();
            let mut texture_array = TextureArray::default();
            self.size_to_column.insert(*size, index);

            let pixels = [255, 0, 255, 255, 20, 20, 20, 255];
            let count = (size.0 * size.1) as usize / (pixels.len() / PIXEL_SIZE);
            texture_array.data.append(&mut pixels.repeat(count));
            texture_array.textures.push(("MISSING".into(), 0));

            (index, self.columns.push_mut(texture_array))
        }
    }

    fn associate(&mut self, id: usize, matrix_pos: UVec2) {
        const ALLOCATE_EXTRA: usize = 8;
        if id >= self.ids.len() {
            self.ids.resize(id + ALLOCATE_EXTRA, UVec2::ZERO);
        }
        self.ids[id] = matrix_pos;
    }

    pub fn record_missing(&mut self, id: usize, size: TextureSize) {
        let (column, _) = self.get_or_create_column(&size);
        self.associate(id, UVec2::new(column as u32, 0));
    }

    pub fn insert(&mut self, name: String, id: usize, size: TextureSize, mut texture: Vec<u8>) {
        let (column, texture_array) = self.get_or_create_column(&size);
        let row = texture_array.textures.len();

        texture_array.data.append(&mut texture);
        texture_array.textures.push((name, id as u32));
        self.associate(id, UVec2::new(column as u32, row as u32));
    }

    pub fn finalize(&mut self) -> Vec<Image> {
        let mut columns = self.size_to_column.iter().collect::<Vec<_>>();
        columns.sort_by(|(_, c0), (_, c1)| c0.cmp(c1));

        columns
            .into_iter()
            .map(|((width, height), column)| {
                let texture_array = &mut self.columns[*column];
                let layers = texture_array.textures.len();
                let data = mem::take(&mut texture_array.data);

                let mut image = Image::new(
                    Extent3d {
                        width: *width,
                        height: *height * layers as u32,
                        depth_or_array_layers: 1,
                    },
                    TextureDimension::D2,
                    data,
                    TEXTURE_FORMAT,
                    RenderAssetUsages::default(),
                );

                image
                    .reinterpret_stacked_2d_as_array(layers as u32)
                    .expect(&format!(
                        "reinterpretation failed ({width}x{height} -> {width}x{height}x{layers})"
                    ));

                image
            })
            .collect::<Vec<_>>()
    }
}
