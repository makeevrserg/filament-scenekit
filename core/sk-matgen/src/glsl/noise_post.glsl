    int sk_octaves(float octaves) { return int(clamp(floor(octaves + 0.5), 1.0, 16.0)); }
    int sk_vertex_octaves(float vertexOctaves, float octaves) {
        return min(int(clamp(floor(vertexOctaves + 0.5), 0.0, 16.0)), sk_octaves(octaves));
    }
    float sk_fbm_ss(float octaves, float omega) {
        int n = sk_octaves(octaves);
        float om = clamp(omega, 0.0, 1.0);
        float r = om * om;
        if (r <= 0.0) return 1.0;
        if (r >= 0.999) {
            float sum = 0.0;
            float term = 1.0;
            for (int i = 0; i < n; i++) { sum += term; term *= r; }
            return sum;
        }
        return (1.0 - pow(r, float(n))) / (1.0 - r);
    }
    float sk_noise_post(float v, float gamma, float contrast, float invert, float power, bool turbulence) {
        v = turbulence ? (1.0 * v + 0.4) : (0.5 * v + 0.5);
        v = (pow(clamp(v, 0.0, 1.0), max(gamma, 0.01)) - 0.5) * (1.0 + contrast) + 0.5;
        return mix(v, 1.0 - v, clamp(invert, 0.0, 1.0)) * power;
    }
