import bevy_pbr::render::{
  forward_io::VertexOutput,
  mesh_view_bindings::{view, globals},
  pbr_types::{PbrInput, pbr_input_new},
  pbr_functions,
};

enable primitive_index;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage, read> texture_indices: array<u32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<storage, read> texture_flags: array<u32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<storage, read> special_texture_kinds: array<u32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var<storage, read> texture_id_to_matrix_id: array<vec2u>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var<storage, read> texture_id_to_uv_scale: array<vec2f>;

@group(constants::MATERIAL_BIND_GROUP) @binding(5) var texture_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var textures16: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(7) var textures32: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(8) var textures64: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(9) var textures128: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(10) var textures256: texture_2d_array<f32>;

@group(constants::MATERIAL_BIND_GROUP) @binding(11) var lightmap_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(12) var lightmaps: texture_2d_array<f32>;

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
    let uv_scale = texture_id_to_uv_scale[texture_index];

    var pbr_input: PbrInput = pbr_input_new();
    pbr_input.is_orthographic = view.clip_from_view[3].w == 1.0;
    pbr_input.V = pbr_functions::calculate_view(mesh.world_position, pbr_input.is_orthographic);
    pbr_input.N = normalize(pbr_input.world_normal);
    pbr_input.material.perceptual_roughness = 1.0;

    if special_texture_kind != TEXTURE_SKY {
      // Regular texture + lightmap
      let color = sample(matrix_id, mesh.uv * uv_scale);
      let light = textureSample(lightmaps, lightmap_sampler, mesh.uv_b, 0);
      pbr_input.material.base_color = color * light * 128.0;
    } else {
      // Placeholder sky
      let normal = normalize(pbr_input.V * vec3f(1.0, 3.0, 1.0));
      let uv = vec2f(dot(normal, vec3f(0, 0, 1)), dot(normal, vec3f(1, 0, 0)));
      pbr_input.material.base_color = vec4f(0.0, uv.x, uv.y, 1.0);
    }

    return pbr_functions::apply_pbr_lighting(pbr_input);
}

fn sample(id: vec2u, uv: vec2f) -> vec4f {
  switch id.x {
      case 0: { return textureSample(textures16, texture_sampler, uv, id.y); }
      case 1: { return textureSample(textures32, texture_sampler, uv, id.y); }
      case 2: { return textureSample(textures64, texture_sampler, uv, id.y); }
      case 3: { return textureSample(textures128, texture_sampler, uv, id.y); }
      default: { return textureSample(textures256, texture_sampler, uv, id.y); }
  }
}
