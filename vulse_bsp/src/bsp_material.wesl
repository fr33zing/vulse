import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_functions,
    mesh_view_bindings::view,
    mesh_view_bindings::globals,
    pbr_types::{STANDARD_MATERIAL_FLAGS_DOUBLE_SIDED_BIT, PbrInput, pbr_input_new},
    pbr_functions as fns,
    pbr_bindings,
};
import bevy_core_pipeline::tonemapping::tone_mapping;

enable primitive_index;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage, read> texture_indices: array<u32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<storage, read> texture_flags: array<u32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<storage, read> texture_id_to_matrix_id: array<vec2u>;

@group(constants::MATERIAL_BIND_GROUP) @binding(3) var texture_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var textures16: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var textures32: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var textures64: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(7) var textures128: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(8) var textures256: texture_2d_array<f32>;

@fragment
fn fragment(
    @builtin(front_facing) is_front: bool,
    @builtin(primitive_index) primitive_index: u32,
    mesh: VertexOutput,
) -> @location(0) vec4<f32> {
    var pbr_input: PbrInput = pbr_input_new();

    let texture_index = texture_indices[primitive_index];
    let texture_flags = texture_flags[primitive_index];
    let matrix_id = texture_id_to_matrix_id[texture_index];

    pbr_input.material.base_color = sample(matrix_id, mesh.uv);
    pbr_input.material.perceptual_roughness = 1.0;
    // pbr_input.material.reflectance = 0.0;

    //
    // Bullshit below
    //

    @if(VERTEX_COLORS)
    pbr_input.material.base_color = pbr_input.material.base_color * mesh.color;
    pbr_input.is_orthographic = view.clip_from_view[3].w == 1.0;
    pbr_input.N = normalize(pbr_input.world_normal);

    @if(VERTEX_TANGENTS) {
        let Nt = textureSampleBias(
            pbr_bindings::normal_map_texture,
            pbr_bindings::normal_map_sampler,
            mesh.uv,
            view.mip_bias
        ).rgb;
        let TBN = fns::calculate_tbn_mikktspace(mesh.world_normal, mesh.world_tangent);
        pbr_input.N = fns::apply_normal_mapping(
            pbr_input.material.flags,
            TBN,
            double_sided,
            is_front,
            Nt,
        );
    }

    pbr_input.V = fns::calculate_view(mesh.world_position, pbr_input.is_orthographic);

    return fns::apply_pbr_lighting(pbr_input);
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
