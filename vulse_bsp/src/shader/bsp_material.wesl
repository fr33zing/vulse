import bevy_pbr::render::{
  forward_io::VertexOutput,
  mesh_view_bindings::{view, globals},
  pbr_types::{PbrInput, pbr_input_new},
  pbr_functions,
};

enable primitive_index;
enable wgpu_binding_array;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage, read> texture_indices: array<u32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<storage, read> texture_flags: array<u32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<storage, read> special_texture_kinds: array<u32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var<storage, read> texture_id_to_matrix_id: array<vec2u>;

@group(constants::MATERIAL_BIND_GROUP) @binding(4) var texture_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var textures: binding_array<texture_2d_array<f32>>;

@group(constants::MATERIAL_BIND_GROUP) @binding(6) var lightmap_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(7) var lightmaps: binding_array<texture_2d<f32>>;

const TEXTURE_NORMAL: u32 = 0;
const TEXTURE_LIQUID: u32 = 1;
const TEXTURE_SKY: u32 = 2;

@fragment
fn fragment(
  @builtin(primitive_index) primitive_index: u32,
  mesh: VertexOutput,
) -> @location(0) vec4<f32> {
  let texture_index = texture_indices[primitive_index];
  let texture_flags = texture_flags[primitive_index];
  let special_texture_kind = special_texture_kinds[primitive_index];
  let matrix_id = texture_id_to_matrix_id[texture_index];

  if special_texture_kind == TEXTURE_SKY {
    let V = pbr_functions::calculate_view(mesh.world_position, false);
    let normal = normalize(V * vec3f(1.0, 3.0, 1.0));
    let uv = vec2f(dot(normal, vec3f(0, 0, 1)), dot(normal, vec3f(1, 0, 0)));
    return vec4f(0.0, uv.x, uv.y, 1.0);
  }

  let light = textureSample(lightmaps[0], lightmap_sampler, mesh.uv_b);
  return sample(matrix_id, mesh.uv) * light * 2.0;
}

fn sample(id: vec2u, uv: vec2f) -> vec4f {
  return textureSample(textures[id.x], texture_sampler, uv, id.y);
}
