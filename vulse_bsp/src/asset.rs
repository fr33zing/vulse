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

//
// BSP
//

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
        //
        // BSP
        //

        let mut bsp_buf = Vec::new();
        reader.read_to_end(&mut bsp_buf).await?;
        let bsp = qbsp::BspData::parse(BspParseInput {
            bsp: &bsp_buf,
            lit: None,
            settings: BspParseSettings::default(),
        })?;

        let meshes = mesh_bsp(&bsp);

        let mut texture_matrix = TextureMatrix::default();

        load_embedded_textures(&bsp, &mut texture_matrix);

        // let mut texture_names = HashMap::<String, usize>::new();
        // data.textures.iter().enumerate().for_each(|(id, texture)| {
        //     if let Some(texture) = texture {
        //         texture_names.insert(texture.header.name.to_string(), id);
        //     }
        // });

        //
        // WAD
        //

        // let mut wad_src = File::open("/home/dylan/quakedev/wad/start.wad")?;
        // let mut textures = HashMap::<String, quake_util::lump::Image>::new();
        // let mut palette: Option<Vec<[u8; 3]>> = None;

        // let Ok((mut parser, _warnings)) = quake_util::wad::Parser::new(&mut wad_src) else {
        //     bail!("Error loading WAD");
        // };

        // // TODO magic numbers
        // for (name, entry) in parser.directory() {
        //     match entry.kind() {
        //         64 => {
        //             let p = parser.parse_palette(&entry)?;
        //             palette = Some(p.to_vec());
        //         }
        //         68 if texture_names.contains_key(&name) => {
        //             let miptex = parser.parse_mip_texture(&entry)?;
        //             let image = miptex.mip(0);
        //             textures.insert(name.to_owned(), image.clone());
        //             println!("loaded texture {name}");
        //         }
        //         _ => {}
        //     }
        // }

        // let Some(palette) = palette else {
        //     bail!("no palette");
        // };

        // for (name, texture) in textures {
        //     let data = texture
        //         .pixels()
        //         .iter()
        //         .flat_map(|color_id| {
        //             let c = palette[*color_id as usize];
        //             [c[0], c[1], c[2], 255]
        //         })
        //         .collect();

        //     let id = *texture_names.get(&name).expect("missing texture");
        //     if let Err(e) = texture_matrix.insert(id, data, texture.width()) {
        //         warn!("failed to load texture \"{name}\" - {e}");
        //     };
        // }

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
