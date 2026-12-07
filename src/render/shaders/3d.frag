#version 330 core
const int MAX_CASCADES = 4; // keep in sync with CASCADE_COUNT in lighting.rs

uniform sampler2D u_texture;
uniform sampler2DShadow u_shadow_map;
uniform int u_shadows; // 0 = no shadow map bound
uniform int u_shadow_tiles; // tiles along each side of the shadow atlas
uniform mat4 u_light_mvp[MAX_CASCADES]; // each cascade's proj * view, nearest first
uniform float u_shadow_texel[MAX_CASCADES]; // world-space size of one texel in each cascade
uniform int u_cascade_count;
uniform vec4 u_color;
uniform vec3 u_sun_dir; // direction towards the light

in vec3 v_normal;
in vec2 v_uv;
in vec3 v_world_pos;
out vec4 color;

// Where `p`, running 0 to 1 across tile `tile`, lands in the atlas
vec2 atlas_uv(vec2 p, int tile) {
    vec2 corner = vec2(tile % u_shadow_tiles, tile / u_shadow_tiles);
    return (corner + p) / float(u_shadow_tiles);
}

// Where `world_pos` lands in cascade `i`, looking from slightly off the surface so it can't
// shadow itself
vec3 cascade_coords(int i, vec3 world_pos, vec3 n, vec3 l) {
    float slope = 1.0 - clamp(dot(n, l), 0.0, 1.0);
    vec3 offset = n * u_shadow_texel[i] * (1.0 + 2.0 * slope);
    vec4 p = u_light_mvp[i] * vec4(world_pos + offset, 1.0);
    return p.xyz / p.w * 0.5 + 0.5;
}

// Whether `p` is far enough inside a tile that the blur around it stays in that tile
bool inside_tile(vec3 p) {
    float margin = 2.0 * float(u_shadow_tiles) / float(textureSize(u_shadow_map, 0).x);
    return all(greaterThan(p.xy, vec2(margin))) && all(lessThan(p.xy, vec2(1.0 - margin)))
        && p.z >= 0.0 && p.z <= 1.0;
}

// The first cascade that holds `world_pos`, or -1 if none do
int pick_cascade(vec3 world_pos, vec3 n, vec3 l, out vec3 p) {
    for (int i = 0; i < u_cascade_count; i++) {
        p = cascade_coords(i, world_pos, n, l);
        if (inside_tile(p)) return i;
    }
    return -1;
}

// How lit `p` is in cascade `i`, averaging a 3x3 block of texels to soften the edge
float sample_cascade(int i, vec3 p) {
    vec2 uv = atlas_uv(p.xy, i);
    vec2 texel = 1.0 / vec2(textureSize(u_shadow_map, 0));
    float lit = 0.0;
    for (int x = -1; x <= 1; x++)
        for (int y = -1; y <= 1; y++)
            lit += texture(u_shadow_map, vec3(uv + vec2(x, y) * texel, p.z));
    return lit / 9.0;
}

// 1.0 = fully lit, 0.0 = fully shadowed
float shadow_visibility(vec3 world_pos, vec3 n, vec3 l) {
    if (u_shadows == 0) return 1.0;
    vec3 p;
    int i = pick_cascade(world_pos, n, l, p);
    if (i < 0) return 1.0; // past the shadow distance
    float lit = sample_cascade(i, p);
    if (i == u_cascade_count - 1) {
        float edge = max(abs(p.x - 0.5), abs(p.y - 0.5)) * 2.0;
        lit = mix(lit, 1.0, smoothstep(0.8, 1.0, edge));
    }
    return lit;
}

void main() {
    vec3 n = normalize(v_normal);
    vec3 l = normalize(u_sun_dir);
    float diffuse = max(dot(n, l), 0.0) * shadow_visibility(v_world_pos, n, l);
    vec4 base = texture(u_texture, v_uv) * u_color;
    color = vec4(base.rgb * (0.2 + 0.8 * diffuse), base.a);
}
