#version 330 core
uniform sampler2D u_texture;
uniform sampler2DShadow u_shadow_map;
uniform int u_shadow_tiles;
uniform int u_shadows; // 0 = no shadow map bound
uniform vec4 u_color;
uniform vec3 u_sun_dir; // direction towards the light

vec2 atlas_uv(vec2 p, int tile) {
    vec2 corner = vec2(tile % u_shadow_tiles, tile / u_shadow_tiles);
    return (corner + p) / float(u_shadow_tiles);
}

in vec3 v_normal;
in vec2 v_uv;
in vec4 v_light_space_pos;
out vec4 color;

// 1.0 = fully lit, 0.0 = fully shadowed. Averages a 3x3 block of texels to soften the edge.
float shadow_visibility() {
    if (u_shadows == 0) return 1.0;
    vec3 p = v_light_space_pos.xyz / v_light_space_pos.w * 0.5 + 0.5;
    if (p.z > 1.0) return 1.0; // past the light's far plane
    float edge = max(abs(p.x - 0.5), abs(p.y - 0.5)) * 2.0; // 0 at the center, 1 at the box edge
    if (edge >= 1.0) return 1.0; // outside the shadow map
    vec2 uv = atlas_uv(p.xy, 0);
    vec2 texel = 1.0 / vec2(textureSize(u_shadow_map, 0));
    float lit = 0.0;
    for (int x = -1; x <= 1; x++)
        for (int y = -1; y <= 1; y++)
            lit += texture(u_shadow_map, vec3(uv + vec2(x, y) * texel, p.z));
    return mix(lit / 9.0, 1.0, smoothstep(0.8, 1.0, edge));
}

void main() {
    vec3 n = normalize(v_normal);
    vec3 l = normalize(u_sun_dir);
    float diffuse = max(dot(n, l), 0.0) * shadow_visibility();
    vec4 base = texture(u_texture, v_uv) * u_color;
    color = vec4(base.rgb * (0.2 + 0.8 * diffuse), base.a);
}
