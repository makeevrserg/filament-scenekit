    uint sk_pcg(uint v) {
        uint s = v * 747796405u + 2891336453u;
        uint w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
        return (w >> 22u) ^ w;
    }
    float sk_g4(uint h, float x, float y, float z, float t) {
        uint g = h >> 27u;
        float u = (g < 24u) ? x : y;
        float v = (g < 16u) ? y : z;
        float w = (g < 8u) ? z : t;
        return (((g & 1u) == 0u) ? u : -u) + (((g & 2u) == 0u) ? v : -v) + (((g & 4u) == 0u) ? w : -w);
    }
    float sk_cube(uvec4 hz0, uvec4 hz1, uint cell, vec3 f, float ft, vec3 u) {
        float n000 = sk_g4(sk_pcg(hz0.x + cell), f.x,       f.y,       f.z,       ft);
        float n100 = sk_g4(sk_pcg(hz0.y + cell), f.x - 1.0, f.y,       f.z,       ft);
        float n010 = sk_g4(sk_pcg(hz0.z + cell), f.x,       f.y - 1.0, f.z,       ft);
        float n110 = sk_g4(sk_pcg(hz0.w + cell), f.x - 1.0, f.y - 1.0, f.z,       ft);
        float n001 = sk_g4(sk_pcg(hz1.x + cell), f.x,       f.y,       f.z - 1.0, ft);
        float n101 = sk_g4(sk_pcg(hz1.y + cell), f.x - 1.0, f.y,       f.z - 1.0, ft);
        float n011 = sk_g4(sk_pcg(hz1.z + cell), f.x,       f.y - 1.0, f.z - 1.0, ft);
        float n111 = sk_g4(sk_pcg(hz1.w + cell), f.x - 1.0, f.y - 1.0, f.z - 1.0, ft);
        float z0 = mix(mix(n000, n100, u.x), mix(n010, n110, u.x), u.y);
        float z1 = mix(mix(n001, n101, u.x), mix(n011, n111, u.x), u.y);
        return mix(z0, z1, u.z);
    }
    float sk_fade(float t) { return t * t * t * (t * (t * 6.0 - 15.0) + 10.0); }
    float sk_noise4(vec3 p, float t, uint hOct, uint cells) {
        vec3 fl = floor(p);
        vec3 f = p - fl;
        uvec3 ic = uvec3(ivec3(fl));
        float tf = floor(t);
        float ft = t - tf;
        uint w0 = (tf == 0.0) ? 0u : (uint(tf) % cells);
        uint hx0 = sk_pcg(hOct + ic.x);
        uint hx1 = sk_pcg(hOct + ic.x + 1u);
        uint hxy00 = sk_pcg(hx0 + ic.y);
        uint hxy10 = sk_pcg(hx1 + ic.y);
        uint hxy01 = sk_pcg(hx0 + ic.y + 1u);
        uint hxy11 = sk_pcg(hx1 + ic.y + 1u);
        uvec4 hz0 = uvec4(sk_pcg(hxy00 + ic.z), sk_pcg(hxy10 + ic.z), sk_pcg(hxy01 + ic.z), sk_pcg(hxy11 + ic.z));
        uvec4 hz1 = uvec4(sk_pcg(hxy00 + ic.z + 1u), sk_pcg(hxy10 + ic.z + 1u), sk_pcg(hxy01 + ic.z + 1u), sk_pcg(hxy11 + ic.z + 1u));
        vec3 u = vec3(sk_fade(f.x), sk_fade(f.y), sk_fade(f.z));
        float a = sk_cube(hz0, hz1, w0, f, ft, u);
        if (ft == 0.0) {
            return a;
        }
        uint w1 = (w0 + 1u) % cells;
        float b = sk_cube(hz0, hz1, w1, f, ft - 1.0, u);
        return mix(a, b, sk_fade(ft));
    }
