out vec4 color;

const int DIRECTIONS = 8; // per side, so 64 in all
const int STEPS = 20;
const vec3 GROUND_ALBEDO = vec3(0.1); // mostly sea

void main() {
    float alt, mu;
    small_lut_point(gl_FragCoord.xy, alt, mu);
    vec3 p = vec3(0.0, PLANET_R + max(alt, 1.0), 0.0);
    vec3 sun = vec3(sqrt(1.0 - mu * mu), mu, 0.0);

    vec3 twice = vec3(0.0); // sunlight that reaches here after exactly two scatters
    vec3 returned = vec3(0.0); // how much light from here scatters back to here
    for (int i = 0; i < DIRECTIONS; i++) {
        for (int j = 0; j < DIRECTIONS; j++) {
            // Spread evenly over the sphere
            float cos_t = 1.0 - 2.0 * (float(i) + 0.5) / float(DIRECTIONS);
            float sin_t = sqrt(1.0 - cos_t * cos_t);
            float phi = 2.0 * PI * (float(j) + 0.5) / float(DIRECTIONS);
            vec3 dir = vec3(sin_t * cos(phi), cos_t, sin_t * sin(phi));

            float ground = ray_sphere(p, dir, PLANET_R).x;
            float t_end = ground > 0.0 ? ground : ray_sphere(p, dir, ATMOS_R).y;
            float dt = t_end / float(STEPS);

            vec3 trans = vec3(1.0);
            for (int k = 0; k < STEPS; k++) {
                vec3 x = p + dir * (float(k) + 0.5) * dt;
                vec2 density;
                vec3 scattering, extinction;
                air_at(length(x) - PLANET_R, density, scattering, extinction);
                vec3 step_trans = exp(-extinction * dt);
                vec3 scattered = trans * scattering * (1.0 - step_trans) / extinction;

                returned += scattered;
                if (ray_sphere(x, sun, PLANET_R).x <= 0.0) {
                    twice += scattered * sun_transmittance(x, sun) / (4.0 * PI);
                }
                trans *= step_trans;
            }

            // Sunlight off the ground
            if (ground > 0.0) {
                vec3 hit = p + dir * ground;
                float facing = max(dot(normalize(hit), sun), 0.0);
                twice += trans * sun_transmittance(hit, sun) * facing * GROUND_ALBEDO / PI;
            }
        }
    }
    float n = float(DIRECTIONS * DIRECTIONS);
    color = vec4((twice / n) / (1.0 - returned / n), 1.0); // each bounce past the second is `returned` times the one before
}
