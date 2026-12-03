uniform vec3 u_sun_dir;

in vec2 v_corner;
in vec3 v_light;
in vec3 v_inscatter;

out vec4 color;

void main() {
    float glow = max(1.0 - dot(v_corner, v_corner), 0.0);
    glow *= glow;
    vec3 l = normalize(u_sun_dir);
    float on = 1.0 - smoothstep(-0.05, 0.1, l.y); // switched on around sunset
    color = vec4(tonemap(v_light * glow + v_inscatter, l), glow * on);
}
