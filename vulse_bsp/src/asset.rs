use std::{
    fs::File,
    io::{Cursor, Read},
    mem,
    path::PathBuf,
};

use bevy::{
    asset::{io::Reader, Asset, AssetLoader, Handle, LoadContext, LoadedAsset, RenderAssetUsages},
    color::Color,
    image::{Image, ImageSampler},
    log::warn,
    math::Vec2,
    mesh::Mesh,
    pbr::StandardMaterial,
    platform::collections::{HashMap, HashSet},
    reflect::TypePath,
    render::{
        render_resource::{Extent3d, TextureDimension, TextureFormat},
        storage::ShaderBuffer,
    },
};
use qbsp::{
    mesh::lightmap::{ComputeLightmapSettings, PerSlotLightmapPacker},
    BspData, BspParseInput, BspParseSettings, QUAKE_PALETTE,
};

use crate::{
    entities::parse_entities, material::BspMaterialParts, mesh::BspLightmap, mesh_bsp,
    texture::TextureMatrix, BspMaterial,
};

#[derive(Asset, TypePath, Debug)]
pub struct Bsp {
    pub data: BspData,
    pub meshes: Vec<(Handle<Mesh>, Handle<BspMaterial>)>,
    pub entities: Vec<HashMap<String, String>>,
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
        let bsp = load_bsp(reader).await?;
        let (meshes, lightmap) = mesh_bsp(&bsp);
        let mut texture_matrix = TextureMatrix::default();

        load_embedded_textures(&bsp, &mut texture_matrix);

        let lightmaps = lightmap
            .unwrap()
            .images
            .into_iter()
            .enumerate()
            .map(|(i, l)| subasset(("Lightmap", 0, i), l, load_context))
            .collect::<Vec<_>>();

        let texture_id_to_matrix_id =
            shader_buffer((0, 0), mem::take(&mut texture_matrix.ids), load_context);
        let textures = texture_matrix
            .finalize()
            .into_iter()
            .enumerate()
            .map(|(i, image)| subasset(("TextureColumn", 0, i), image, load_context))
            .collect::<Vec<_>>();
        let meshes = meshes
            .into_iter()
            .enumerate()
            .map(|(j, (mesh, parts))| {
                let mesh = subasset(("Mesh", 0, j), mesh, load_context);
                let material = subasset(
                    ("Material", 0, j),
                    BspMaterial::new(
                        &shader_buffer((2, j), parts.texture_indices, load_context),
                        &shader_buffer((3, j), parts.texture_flags, load_context),
                        &shader_buffer((4, j), parts.special_texture_kinds, load_context),
                        &texture_id_to_matrix_id,
                        textures.as_slice(),
                        lightmaps.as_slice(),
                    ),
                    load_context,
                );

                (mesh, material)
            })
            .collect::<Vec<_>>();

        let entities = parse_entities(&bsp.entities);

        Ok(Bsp {
            data: bsp,
            meshes,
            entities,
        })
    }

    fn extensions(&self) -> &[&str] {
        &["bsp"]
    }
}

async fn load_bsp(reader: &mut dyn Reader) -> anyhow::Result<BspData> {
    let mut bsp_buf = Vec::new();
    reader.read_to_end(&mut bsp_buf).await?;
    Ok(BspData::parse(BspParseInput {
        bsp: &bsp_buf,
        lit: None,
        settings: BspParseSettings::default(),
    })?)
}

fn subasset<A: Asset>(
    (kind, i, j): (&str, usize, usize),
    asset: A,
    load_context: &mut LoadContext<'_>,
) -> Handle<A> {
    let label = format!("{}#{kind}{i}_{j}", load_context.path());
    load_context.add_labeled_asset(label, asset)
}

fn shader_buffer<T: bytemuck::NoUninit>(
    (i, j): (usize, usize),
    buf: Vec<T>,
    load_context: &mut LoadContext<'_>,
) -> Handle<ShaderBuffer> {
    subasset(
        ("ShaderBuffer", i, j),
        ShaderBuffer::from(buf),
        load_context,
    )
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
            texture_matrix.record_missing(id, (64, 64));
            continue;
        };

        let name = &texture.header.name.to_string();
        let palette = &texture
            .data
            .palette
            .as_ref()
            .unwrap_or(&QUAKE_PALETTE)
            .colors;
        let (w, h) = (texture.header.width, texture.header.height);
        let mut size = (w, h);
        let texture_data = texture
            .data
            .full
            .as_ref()
            .map(|indexed_colors| indexed_to_rgbau8(name, palette, indexed_colors));

        let Some(mut texture_data) = texture_data else {
            texture_matrix.record_missing(id, size);
            continue;
        };

        texture_matrix.insert(name.clone(), id, size, texture_data);
    }
}
