use std::{f32::consts::PI, mem::swap};

use bevy::{
    asset::RenderAssetUsages,
    color::Color,
    math::{DVec2, Quat, Vec2, Vec3, Vec4},
    mesh::{Indices, Mesh, MeshCompressionArgs, PrimitiveTopology},
};
use qbsp::{
    data::{
        texture::{BspSurfaceFlags, BspTextureHeader},
        BspEdge, BspFace, BspTexInfo,
    },
    mesh::lightmap::{ComputeLightmapSettings, DefaultLightmapPacker, PerStyleLightmapPacker},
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

const SCALE: Vec3 = Vec3::splat(1.0 / 39.37008);
const ROTATION_AXIS: Vec3 = Vec3::X;
const ROTATION: f32 = PI / -2.0;

pub fn mesh_bsp(bsp: &BspData) -> Vec<(Mesh, BspMaterialParts)> {
    bsp.models
        .iter()
        .map(|model| {
            let mut parts = BspMeshParts::default();

            (model.first_face..model.first_face + model.num_faces)
                .map(|face_id| &bsp.faces[face_id as usize])
                .for_each(|face| mesh_face(&bsp, face, &mut parts));

            let mesh = Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::default(),
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, parts.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, parts.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, parts.uvs)
            .with_inserted_indices(Indices::U32(parts.indices))
            .scaled_by(SCALE)
            .rotated_by(Quat::from_axis_angle(ROTATION_AXIS, ROTATION))
            .compressed_mesh(&MeshCompressionArgs::regular())
            .unwrap();

            (mesh, parts.material_parts)
        })
        .collect()
}

fn mesh_face(bsp: &BspData, face: &BspFace, parts: &mut BspMeshParts) {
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
