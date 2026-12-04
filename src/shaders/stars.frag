uniform vec3 u_sun_dir;

in vec2 v_corner;
in vec3 v_star;
in vec3 v_sky;

out vec4 color;

void main() {
    float glow = max(1.0 - dot(v_corner, v_corner), 0.0);
    glow *= glow;
    color = vec4(tonemap(v_sky + v_star * glow, normalize(u_sun_dir)), glow);
}
