uniform mat4 u_model_matrix;
uniform mat4 u_view_matrix;
uniform mat4 u_proj_matrix;
uniform vec3 u_sun_dir;
uniform vec3 u_camera_pos;
uniform float u_screen_height; // [px]

layout(location = 0) in vec3 a_position;
layout(location = 1) in vec3 a_normal; // which way a threshold light's green side faces, zero for white lights
layout(location = 2) in vec2 a_uv; // which corner of the light's square, -1 to 1

out vec2 v_corner;
out vec3 v_light; // what reaches the camera through the haze
out vec3 v_inscatter;

const float LIGHT_RADIUS = 0.3; // [m] up close
const float MIN_RADIUS_PX = 1.5; // never smaller than this on screen
const float INTENSITY = 0.5;
const vec3 WHITE = vec3(1.0, 0.8, 0.5);
const vec3 GREEN = vec3(0.0, 1.0, 0.1);
const vec3 RED = vec3(1.0, 0.02, 0.0);

void main() {
    vec4 world_pos = u_model_matrix * vec4(a_position, 1.0);
    vec3 l = normalize(u_sun_dir);

    // Bend it down with the curve of the earth
    vec2 d = world_pos.xz - u_camera_pos.xz;
    vec4 curved = world_pos;
    curved.y -= dot(d, d) / (2.0 * PLANET_R);
    vec4 view_pos = u_view_matrix * curved;
    float dist = length(view_pos.xyz);

    // Make sure it's never smaller than MIN_RADIUS_PX
    float px_per_m = 0.5 * u_screen_height * u_proj_matrix[1][1] / dist;
    float radius = max(LIGHT_RADIUS, MIN_RADIUS_PX / px_per_m);

    // Pull it toward the camera so the ground just in front can't hide its bottom half
    float grazing = max(u_camera_pos.y - world_pos.y, 1.0) / dist;
    float pull = min(radius / grazing, 0.5 * dist);
    float shrink = 1.0 - pull / dist;
    view_pos.xyz *= shrink;
    view_pos.xy += a_uv * radius * shrink;
    gl_Position = u_proj_matrix * view_pos;
    v_corner = a_uv;

    // Color the lights based on where we're looking at them from
    vec3 color = WHITE;
    if (dot(a_normal, a_normal) > 0.0) {
        color = dot(u_camera_pos - world_pos.xyz, a_normal) > 0.0 ? GREEN : RED;
    }

    // Some haze between here and the camera
    vec3 view = curved.xyz - u_camera_pos;
    vec3 sum_r, sum_m, sum_ms, trans;
    scatter_sums(u_camera_pos.y, view / length(view), l, length(view), 6, sum_r, sum_m, sum_ms, trans);
    v_light = INTENSITY * color * trans;
    v_inscatter = scatter_light(sum_r, sum_m, sum_ms, view / length(view), l);
}
