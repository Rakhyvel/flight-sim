uniform mat4 u_view_matrix;
uniform mat4 u_proj_matrix;
uniform mat3 u_star_rotation; // among the stars to world
uniform vec3 u_sun_dir;
uniform vec3 u_camera_pos;
uniform float u_screen_height; // [px]
uniform sampler2D u_sky_view;

layout(location = 0) in vec3 a_position; // direction among the stars
layout(location = 1) in vec3 a_normal; // color, scaled by brightness
layout(location = 2) in vec2 a_uv; // which corner of the star's square, -1 to 1

out vec2 v_corner;
out vec3 v_star; // light from the star that makes it through the air
out vec3 v_sky; // the sky behind it

const float STAR_BRIGHTNESS = 0.1;
const float STAR_RADIUS_PX = 1.5;

void main() {
    vec3 dir = u_star_rotation * a_position;
    vec3 sun = normalize(u_sun_dir);

    // A square facing the camera, behind everything at the far plane
    vec3 view = mat3(u_view_matrix) * dir;
    view.xy += a_uv * STAR_RADIUS_PX / (0.5 * u_screen_height * u_proj_matrix[1][1]);
    gl_Position = (u_proj_matrix * vec4(view, 1.0)).xyww;
    v_corner = a_uv;

    // Dimmed and reddened near the horizon, gone below it, washed out by daylight
    vec3 p = vec3(0.0, PLANET_R + max(u_camera_pos.y, 1.0), 0.0);
    bool below = ray_sphere(p, dir, PLANET_R).x > 0.0;
    float dark = 1.0 - smoothstep(-0.05, 0.1, sun.y);
    v_star = below ? vec3(0.0) : STAR_BRIGHTNESS * dark * a_normal * sun_transmittance(p, dir);
    v_sky = sky_lut(u_sky_view, u_camera_pos.y, dir, sun);
}
