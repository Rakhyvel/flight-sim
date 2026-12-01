const float DAY_EXPOSURE = 1.3;
const float NIGHT_EXPOSURE = 12.0;
const vec3 ROD_TINT = vec3(0.7, 1.0, 1.5);

// Convert linear HDR to display, use ACES curve cause it looks cool
vec3 tonemap(vec3 c, vec3 sun) {
    float night = 1.0 - smoothstep(-0.2, 0.0, sun.y);
    c *= exp(mix(log(DAY_EXPOSURE), log(NIGHT_EXPOSURE), night));

    float lum = dot(c, vec3(0.2126, 0.7152, 0.0722));
    c = mix(c, lum * ROD_TINT, night * (1.0 - smoothstep(0.0, 0.3, lum)));

    c = clamp((c * (2.51 * c + 0.03)) / (c * (2.43 * c + 0.59) + 0.14), 0.0, 1.0);
    c = pow(c, vec3(1.0 / 2.2));
    float n = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.5453);
    return c + (n - 0.5) / 255.0;
}
