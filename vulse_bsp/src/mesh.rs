use std::{
    collections::HashMap,
    f32::consts::PI,
    mem::{self, swap},
};

use bevy::{
    asset::RenderAssetUsages,
    color::Color,
    image::{Image, ImageSampler},
    math::{DVec2, Quat, Vec2, Vec3, Vec4},
    mesh::{Indices, Mesh, MeshCompressionArgs, PrimitiveTopology},
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use qbsp::{
    data::{
        texture::{BspSurfaceFlags, BspTextureHeader},
        BspEdge, BspFace, BspTexInfo,
    },
    image::GenericImageView,
    mesh::lightmap::{
        ComputeLightmapSettings, DefaultLightmapPacker, LightmapUvMap, PerSlotLightmapPacker,
        PerStyleLightmapPacker,
    },
    smallvec::SmallVec,
    util::quake_string_to_utf8,
    BspData,
};

use crate::material::BspMaterialParts;

#[repr(u32)]
enum SpecialTextureKind {
    Normal = 0,
    Liquid = 1,
    Sky = 2,
}

#[derive(Default)]
pub struct BspMeshParts {
    pub positions: Vec<Vec3>,
    pub indices: Vec<u32>,
    pub normals: Vec<Vec3>,
    pub uvs: Vec<Vec2>,
    pub lightmap_uvs: Vec<Vec2>,
    pub material_parts: BspMaterialParts,
}

#[derive(Default, Debug)]
pub struct BspLightmap {
    pub size: Vec2,
    pub images: Vec<Image>,
    pub uvs: HashMap<u32, SmallVec<[Vec2; 5]>>,
}

const SCALE: Vec3 = Vec3::splat(1.0 / 39.37008);
const ROTATION_AXIS: Vec3 = Vec3::X;
const ROTATION: f32 = PI / -2.0;

fn parse_entities(data: &[u8]) {
    for byte in data {}
}

pub fn mesh_bsp(bsp: &BspData) -> (Vec<(Mesh, BspMaterialParts)>, Option<BspLightmap>) {
    let lightmap = lightmap(bsp);
    let lightmap_uvs = lightmap.as_ref().map(|x| &x.uvs);

    let meshes = bsp
        .models
        .iter()
        .map(|model| {
            let mut parts = BspMeshParts::default();

            (model.first_face..model.first_face + model.num_faces)
                .for_each(|face_index| mesh_face(&bsp, lightmap_uvs, face_index, &mut parts));

            let mut mesh = Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::default(),
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, parts.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, parts.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, parts.uvs)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, parts.lightmap_uvs)
            .with_inserted_indices(Indices::U32(parts.indices))
            .scaled_by(SCALE)
            .rotated_by(Quat::from_axis_angle(ROTATION_AXIS, ROTATION));

            (mesh, parts.material_parts)
        })
        .collect();

    (meshes, lightmap)
}

fn mesh_face(
    bsp: &BspData,
    lightmap_uvs: Option<&LightmapUvMap>,
    face_index: u32,
    parts: &mut BspMeshParts,
) {
    let face = bsp.faces[face_index as usize];
    let first_index = parts.positions.len() as u32;
    let mut normal = bsp.planes[face.plane_idx.0 as usize].normal;
    if face.plane_side.0 != 0 {
        normal *= -1.0
    }

    let texture_info = &bsp.tex_info[face.texture_info_idx.0 as usize];
    let texture_header = texture_info
        .texture_idx
        .and_then(|idx| bsp.textures.get(idx as usize))
        .and_then(|tex| tex.as_ref())
        .map(|tex| &tex.header);
    let texture_size = texture_header
        .map(|tex| Vec2::new(tex.width as f32, tex.height as f32))
        .unwrap_or(Vec2::ONE);

    for vert in face.vertices(&bsp) {
        parts.positions.push(vert);
        parts.normals.push(normal);

        let uv = texture_info.projection.project(vert);
        parts.uvs.push(uv / texture_size);
    }

    for i in 1..face.num_edges.0 - 1 {
        parts.indices.push(first_index);
        parts.indices.push(first_index + i + 1);
        parts.indices.push(first_index + i);

        parts.material_parts.texture_flags.push(
            texture_info
                .flags
                .texture_flags
                .map_or(0, |flags| flags as u32),
        );
        parts
            .material_parts
            .texture_indices
            .push(texture_info.texture_idx.0.unwrap_or(0));
        parts
            .material_parts
            .special_texture_kinds
            .push(surface_flags_from_texture_name(texture_header) as u32);
    }

    if let Some(uvs) = lightmap_uvs {
        if let Some(uvs) = uvs.get(&face_index) {
            assert_eq!(uvs.len(), face.num_edges.0 as usize);
            parts.lightmap_uvs.extend(uvs);
        }
    }
}

fn surface_flags_from_texture_name(
    texture_header: Option<&BspTextureHeader>,
) -> SpecialTextureKind {
    let Some(texture_header) = texture_header else {
        return SpecialTextureKind::Normal;
    };

    let name = texture_header.name.as_str();

    if name.starts_with("*") {
        SpecialTextureKind::Liquid
    } else if name.starts_with("sky") {
        SpecialTextureKind::Sky
    } else {
        SpecialTextureKind::Normal
    }
}

fn lightmap(bsp: &BspData) -> Option<BspLightmap> {
    let mut lightmap_atlas =
        bsp.compute_lightmap_atlas(PerSlotLightmapPacker::new(ComputeLightmapSettings {
            max_width: 2048,
            max_height: 2048,
            extrusion: 2,
            ..Default::default()
        }));

    let Ok(mut lightmap_atlas) = lightmap_atlas else {
        return None;
    };

    let lightmaps = lightmap_atlas.data.slots.clone().map(|x| {
        let mut image = Image::new_fill(
            Extent3d {
                width: x.width(),
                height: x.height(),
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            // TODO move pixels instead of copying
            x.pixels()
                .flat_map(|y| [y[0], y[1], y[2], 255])
                .collect::<Vec<_>>()
                .as_slice(),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        image.sampler = ImageSampler::linear();
        image
    });

    let dimensions = lightmap_atlas.data.slots[0].dimensions();

    Some(BspLightmap {
        size: Vec2::new(dimensions.0 as f32, dimensions.1 as f32),
        images: lightmaps.to_vec(),
        uvs: lightmap_atlas.uvs,
    })
}
