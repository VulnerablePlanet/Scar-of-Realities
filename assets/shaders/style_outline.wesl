// Contorno geometrico de pantalla (S1B-05).
//
// Lee profundidad y normales del prepass y dibuja tinta donde hay
// discontinuidad: borde de silueta (profundidad) o cambio de normal (arista).
// Cruz de 4 vecinos, umbrales suavizados con smoothstep.
//
// El vertex shader es el fullscreen triangle de Bevy (`FullscreenShader`),
// asi que solo se define el fragment.

@group(0) @binding(0) var scene_color: texture_2d<f32>;
@group(0) @binding(1) var scene_sampler: sampler;
@group(0) @binding(2) var depth_texture: texture_depth_2d;
@group(0) @binding(3) var normal_texture: texture_2d<f32>;
@group(0) @binding(4) var<uniform> settings: OutlineSettings;

struct OutlineSettings {
    intensity: f32,
    depth_threshold: f32,
    normal_threshold: f32,
    thickness: f32,
};

fn read_depth(coords: vec2<i32>) -> f32 {
    return textureLoad(depth_texture, coords, 0);
}

fn read_normal(coords: vec2<i32>) -> vec3<f32> {
    // Las normales del prepass se guardan en [0,1] y se decodifican aquí.
    return normalize(textureLoad(normal_texture, coords, 0).xyz * 2.0 - vec3<f32>(1.0));
}

@fragment
fn fragment(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let dims = vec2<i32>(textureDimensions(depth_texture));
    let center = vec2<i32>(position.xy);
    let uv = position.xy / vec2<f32>(dims);
    let color = textureSample(scene_color, scene_sampler, uv);

    if settings.intensity <= 0.0 {
        return color;
    }

    let offset = max(settings.thickness, 0.5);
    let offsets = array<vec2<i32>, 4>(
        vec2<i32>(i32(offset), 0),
        vec2<i32>(-i32(offset), 0),
        vec2<i32>(0, i32(offset)),
        vec2<i32>(0, -i32(offset)),
    );

    let center_depth = read_depth(center);
    let center_normal = read_normal(center);
    // Cielo/fondo: sin geometría, no se genera contorno interno.
    if center_depth <= 0.0 {
        return color;
    }

    var depth_edge = 0.0;
    var normal_edge = 0.0;
    for (var i = 0; i < 4; i += 1) {
        let neighbor = clamp(center + offsets[i], vec2<i32>(0), dims - vec2<i32>(1));
        let neighbor_depth = read_depth(neighbor);
        if neighbor_depth <= 0.0 {
            continue;
        }
        // Diferencia relativa: independiente de la escala y del reverse-Z.
        let relative = abs(neighbor_depth - center_depth) / max(center_depth, 0.0001);
        depth_edge = max(depth_edge, relative);
        let neighbor_normal = read_normal(neighbor);
        normal_edge = max(normal_edge, 1.0 - clamp(dot(center_normal, neighbor_normal), -1.0, 1.0));
    }

    let depth_mask = smoothstep(settings.depth_threshold, settings.depth_threshold * 2.5, depth_edge);
    let normal_mask = smoothstep(settings.normal_threshold, settings.normal_threshold * 2.0, normal_edge);
    let mask = max(depth_mask, normal_mask) * settings.intensity;

    // Tinta oscura con el alfa del color de escena preservado.
    return vec4<f32>(mix(color.rgb, vec3<f32>(0.02, 0.0, 0.05), clamp(mask, 0.0, 1.0)), color.a);
}
