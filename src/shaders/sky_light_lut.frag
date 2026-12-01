out vec4 color;

const int RINGS = 8;
const int AROUND = 16;

void main() {
    float alt, mu;
    small_lut_point(gl_FragCoord.xy, alt, mu);
    vec3 sun = vec3(sqrt(1.0 - mu * mu), mu, 0.0);

    vec3 sum = vec3(0.0);
    for (int i = 0; i < RINGS; i++) {
        float cos_t = sqrt((float(i) + 0.5) / float(RINGS)); // bunched overhead, where flat ground catches the most
        float sin_t = sqrt(1.0 - cos_t * cos_t);
        for (int j = 0; j < AROUND; j++) {
            float phi = 2.0 * PI * (float(j) + 0.5) / float(AROUND);
            vec3 unused;
            sum += scatter(alt, vec3(sin_t * cos(phi), cos_t, sin_t * sin(phi)), sun, 1e12, 8, unused);
        }
    }
    color = vec4(sum / float(RINGS * AROUND), 1.0);
}
