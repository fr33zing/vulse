use std::{
    fs::File,
    io::{Cursor, Read},
    mem,
    path::PathBuf,
};

use bevy::{
    asset::{io::Reader, Asset, AssetLoader, Handle, LoadContext, LoadedAsset, RenderAssetUsages},
    color::Color,
    image::Image,
    log::warn,
    mesh::Mesh,
    pbr::StandardMaterial,
    platform::collections::{HashMap, HashSet},
    reflect::TypePath,
    render::{
        render_resource::{Extent3d, TextureDimension, TextureFormat},
        storage::ShaderBuffer,
    },
};
use qbsp::{BspData, BspParseInput, BspParseSettings, QUAKE_PALETTE};

use crate::{
    material::{BspMaterialParts, TextureMatrix},
    mesh_bsp, BspMaterial,
};

#[derive(Asset, TypePath, Debug)]
pub struct Bsp {
    pub data: BspData,
    pub meshes: Vec<(Handle<Mesh>, Handle<BspMaterial>)>,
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
        load_context: &mut LoadContext<'_>,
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

        let texture_id_to_matrix_id = subasset(
            load_context,
            ("ShaderBuffer", 0, 0),
            ShaderBuffer::from(mem::take(&mut texture_matrix.ids)),
        );
        let textures = texture_matrix
            .finalize()
            .into_iter()
            .enumerate()
            .map(|(i, image)| subasset(load_context, ("TextureColumn", 0, i), image))
            .collect::<Vec<_>>();
        let meshes = meshes
            .into_iter()
            .enumerate()
            .map(|(i, mesh)| {
                let texture_indices = subasset(
                    load_context,
                    ("ShaderBuffer", 1, i),
                    ShaderBuffer::from(mesh.1.texture_indices),
                );
                let texture_flags = subasset(
                    load_context,
                    ("ShaderBuffer", 2, i),
                    ShaderBuffer::from(mesh.1.texture_flags),
                );

                (
                    subasset(load_context, ("Mesh", 0, i), mesh.0),
                    subasset(
                        load_context,
                        ("Material", 0, i),
                        BspMaterial::new(
                            &texture_indices,
                            &texture_flags,
                            &texture_id_to_matrix_id,
                            textures.as_slice(),
                        ),
                    ),
                )
            })
            .collect::<Vec<_>>();

        let asset = Bsp { data: bsp, meshes };

        Ok(asset)
    }

    fn extensions(&self) -> &[&str] {
        &["bsp"]
    }
}

fn subasset<A: Asset>(
    load_context: &mut LoadContext<'_>,
    (kind, i, j): (&str, usize, usize),
    asset: A,
) -> Handle<A> {
    let label = format!("{}#{kind}{i}_{j}", load_context.path());
    load_context.add_labeled_asset(label, asset)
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
