use std::{
    fs::File,
    io::{Cursor, Read},
    path::PathBuf,
};

use anyhow::bail;
use bevy::{
    asset::{io::Reader, Asset, AssetLoader, LoadContext, RenderAssetUsages},
    color::Color,
    image::Image,
    log::warn,
    mesh::Mesh,
    pbr::StandardMaterial,
    platform::collections::{HashMap, HashSet},
    reflect::TypePath,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use qbsp::{BspData, BspParseInput, BspParseSettings, QUAKE_PALETTE};

use crate::{
    material::{BspMaterialParts, TextureMatrix},
    mesh_bsp, BspMaterial,
};

#[derive(Asset, TypePath, Debug)]
pub struct Bsp {
    pub data: BspData,
    pub meshes: Vec<(Mesh, BspMaterialParts)>,
    pub textures: TextureMatrix,
}

#[derive(Default, TypePath)]
pub struct BspLoader;

impl AssetLoader for BspLoader {
    type Asset = Bsp;
    type Settings = ();
    type Error = anyhow::Error;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        _load_context: &mut LoadContext<'_>,
    ) -> Result<Self::Asset, Self::Error> {
        let mut bsp_buf = Vec::new();
        reader.read_to_end(&mut bsp_buf).await?;
        let bsp = BspData::parse(BspParseInput {
            bsp: &bsp_buf,
            lit: None,
            settings: BspParseSettings::default(),
        })?;

        let meshes = mesh_bsp(&bsp);
        let mut texture_matrix = TextureMatrix::default();

        load_embedded_textures(&bsp, &mut texture_matrix);

        let asset = Bsp {
            data: bsp,
            meshes,
            textures: texture_matrix,
        };

        Ok(asset)
    }

    fn extensions(&self) -> &[&str] {
        &["bsp"]
    }
}

fn indexed_to_rgbau8(texture_name: &str, palette: &[[u8; 3]], data: &[u8]) -> Vec<u8> {
    let cutout = texture_name.as_bytes()[0] == b'{';
    data.iter()
        .flat_map(|color_idx| {
            let a = if cutout && *color_idx == 255 { 0 } else { 255 };
            let [r, g, b] = palette[*color_idx as usize];
            [r, g, b, a]
        })
        .collect()
}

fn load_embedded_textures(bsp: &BspData, texture_matrix: &mut TextureMatrix) {
    for (id, texture) in bsp.textures.iter().enumerate() {
        let Some(texture) = texture else {
            texture_matrix.record_missing(id, 64);
            continue;
        };

        let name = &texture.header.name.to_string();
        let palette = &texture
            .data
            .palette
            .as_ref()
            .unwrap_or(&QUAKE_PALETTE)
            .colors;

        let texture_data = texture
            .data
            .full
            .as_ref()
            .map(|indexed_colors| indexed_to_rgbau8(name, palette, indexed_colors));

        match texture_data {
            Some(data) => texture_matrix.insert(id, texture.header.width, data),
            None => texture_matrix.record_missing(id, texture.header.width),
        }
    }
}
