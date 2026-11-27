// Material del estilo visual propio: contorno irregular + textura pictórica.
//
// Es una extension del material estandar de Bevy: reutiliza
// `pbr_input_from_standard_material` (texturas, UVs, normal map, sombras) y
// solo sustituye lo propio del estilo:
//   1. textura pictórica: fBm filtrado por huella de píxel (sin moiré),
//   2. contorno irregular: cobertura fresnel con antialiasing por `fwidth`.
//
// Mejoras S1B-01 (tinta AA) y S1B-02 (fBm filtrado) de la investigación
// research/investigacion_render_NPR_Bevy_S1-bis.md.

import bevy_pbr::render::{
    pbr_types,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_fragment::pbr_input_from_standard_material,
    forward_io::VertexOutput,
};

// Bindings de la extension (MaterialExtension empieza en 100).
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> outline_color: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var<uniform> params: vec4<f32>;
// x = ink_threshold, y = ink_jitter, z = ink_strength, w = octavas de fBm
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var<uniform> ink: vec4<f32>;

fn clamp01(v: f32) -> f32 {
    return clamp(v, 0.0, 1.0);
}

// Ruido de valor 3D determinista, centrado en [-0.5, 0.5].
fn hash3(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.3183099 + vec3<f32>(0.1, 0.2, 0.3));
    q *= 17.0;
    return fract(q.x * q.y * q.z * (q.x + q.y + q.z));
}

fn value_noise3(p: vec3<f32>) -> f32 {
    let cell = floor(p);
    let f = fract(p);
    // Interpolación quintic: segunda derivada continua, menos banding.
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let n000 = hash3(cell);
    let n100 = hash3(cell + vec3<f32>(1.0, 0.0, 0.0));
    let n010 = hash3(cell + vec3<f32>(0.0, 1.0, 0.0));
    let n110 = hash3(cell + vec3<f32>(1.0, 1.0, 0.0));
    let n001 = hash3(cell + vec3<f32>(0.0, 0.0, 1.0));
    let n101 = hash3(cell + vec3<f32>(1.0, 0.0, 1.0));
    let n011 = hash3(cell + vec3<f32>(0.0, 1.0, 1.0));
    let n111 = hash3(cell + vec3<f32>(1.0, 1.0, 1.0));
    let nx00 = mix(n000, n100, u.x);
    let nx10 = mix(n010, n110, u.x);
    let nx01 = mix(n001, n101, u.x);
    let nx11 = mix(n011, n111, u.x);
    let nxy0 = mix(nx00, nx10, u.y);
    let nxy1 = mix(nx01, nx11, u.y);
    return mix(nxy0, nxy1, u.z) - 0.5;
}

// fBm con atenuación por huella de píxel (GPU Gems 24 via la investigación):
// las octavas más finas que un píxel desaparecen en vez de producir moiré.
fn filtered_fbm(p: vec3<f32>, octaves: u32) -> f32 {
    let rho = max(length(dpdx(p)), length(dpdy(p)));
    var freq = 1.0;
    var amp = 0.5;
    var result = 0.0;
    for (var i = 0u; i < octaves; i += 1u) {
        let weight = 1.0 - smoothstep(0.25, 0.5, rho * freq);
        result += amp * weight * value_noise3(p * freq);
        freq *= 2.03;
        amp *= 0.5;
    }
    return result;
}

// Cobertura de tinta con antialiasing por derivada del umbral.
fn ink_coverage(facing: f32, noise_centered: f32, threshold: f32, jitter: f32) -> f32 {
    let edge = facing - clamp(threshold + jitter * noise_centered, 0.0, 1.0);
    let aa = max(0.5 * fwidth(edge), 0.0001);
    return 1.0 - smoothstep(-aa, aa, edge);
}

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> @location(0) vec4<f32> {
    var pbr_input: pbr_types::PbrInput = pbr_input_from_standard_material(in, is_front);

    let noise_scale = max(params.y, 0.001);
    let painterly = clamp01(params.z);
    let octaves = u32(clamp(ink.w, 1.0, 4.0));

    // Textura pictórica: ruido filtrado en espacio de mundo.
    let p = in.world_position.xyz * noise_scale + vec3<f32>(params.w);
    let pigment = filtered_fbm(p, octaves);
    let pigment2 = filtered_fbm(p * 0.5 + vec3<f32>(7.3, 1.7, 3.1), octaves);
    let painted = mix(pigment, pigment2, 0.5);
    let base_rgb = pbr_input.material.base_color.rgb;
    // El pigmento modula la luminancia; la croma se amplifica para que el
    // estilo nunca apague la paleta saturada.
    let luma = dot(base_rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    let chroma = base_rgb - vec3<f32>(luma);
    let painted_luma = luma * mix(1.0, 1.0 + painted * 1.2, painterly);
    let painted_chroma = chroma * (1.0 + painterly * 0.8);
    pbr_input.material.base_color = vec4<f32>(
        max(painted_luma + painted_chroma, vec3<f32>(0.0)),
        pbr_input.material.base_color.a,
    );

    // Contorno irregular: fresnel con ruido estable de baja frecuencia.
    let facing = clamp01(dot(normalize(pbr_input.N), normalize(pbr_input.V)));
    let edge_noise = filtered_fbm(p * 0.35, 2u);
    let coverage = ink_coverage(facing, edge_noise, ink.x, ink.y);
    let ink_amount = coverage * clamp01(ink.z) * outline_color.a;

    var out: vec4<f32> = apply_pbr_lighting(pbr_input);
    let outlined = mix(out.rgb, outline_color.rgb, ink_amount);
    out = vec4<f32>(outlined, out.a);
    return main_pass_post_lighting_processing(pbr_input, out);
}
