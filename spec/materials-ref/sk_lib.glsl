// Node library for generated .mat fragment blocks. Compile-checked inside matc 1.81.1 (scratch material), semantics read from Tride GLSL; see ../MATERIALS.md

    const vec3 SK_LUMA = vec3(0.2126, 0.7152, 0.0722);
    float sk_luma(vec3 c) { return clamp(dot(c, SK_LUMA), 0.0, 1.0); }

    // transform node, 3D (noise): rotation XYZ in degrees, order Rx*Ry*Rz, scale 0 behaves as +1e-6 magnitude
    vec3 sk_xf3(vec3 p, vec3 scale, vec3 rotDeg, vec3 translation) {
        vec3 r = radians(rotDeg);
        float cx = cos(r.x), sx = sin(r.x), cy = cos(r.y), sy = sin(r.y), cz = cos(r.z), sz = sin(r.z);
        mat3 Rx = mat3(vec3(1.0, 0.0, 0.0), vec3(0.0, cx, -sx), vec3(0.0, sx, cx));
        mat3 Ry = mat3(vec3(cy, 0.0, sy), vec3(0.0, 1.0, 0.0), vec3(-sy, 0.0, cy));
        mat3 Rz = mat3(vec3(cz, -sz, 0.0), vec3(sz, cz, 0.0), vec3(0.0, 0.0, 1.0));
        return ((Rx * Ry) * Rz * (p - translation)) / (max(abs(scale), vec3(1e-6)) * (step(vec3(0.0), scale) * 2.0 - vec3(1.0)));
    }
    // transform node, 2D (uv): input is (u, 1-v); pivot is the centre
    vec2 sk_xf2(vec2 uv, vec3 scale, vec3 rotDeg, vec3 translation) {
        float a = radians(rotDeg.z);
        float c = cos(a), s = sin(a);
        vec2 sc = scale.xy;
        return (mat2(vec2(c, -s), vec2(s, c)) * ((uv - vec2(0.5)) - translation.xy)) / (max(abs(sc), vec2(1e-6)) * (step(vec2(0.0), sc) * 2.0 - vec2(1.0))) + vec2(0.5);
    }
    // gradient_generator
    float sk_rep(float x, float repetition, bool mirror) {
        x *= repetition;
        return mirror ? 1.0 - abs(mod(x, 2.0) - 1.0) : clamp(x, 0.0, 1.0);
    }
    float sk_gen_post(float g, float gamma, float invert) {
        float r = (gamma == 1.0) ? g : pow(max(g, 0.0), max(gamma, 0.01));
        return mix(r, 1.0 - r, clamp(invert, 0.0, 1.0));
    }
    float sk_gen_radial(vec2 uv) { return length(uv - vec2(0.5)) * 2.0; }
    float sk_gen_polygon(vec2 uv, float sides) {
        vec2 c = uv - vec2(0.5);
        float n = max(floor(sides + 0.5), 3.0);
        float sector = 6.2831855 / n;
        float a = atan(c.y, c.x);
        return length(c) * 2.0 * cos(a - sector * floor(a / sector + 0.5));
    }
    // gradient: t = sk_luma(input.rgb); stops chained, segment k uses (p[k-1], p[k])
    vec3 sk_seg(float t, float p0, vec3 c0, float p1, vec3 c1, bool smoothInterp) {
        float f = clamp((t - p0) / max(p1 - p0, 1e-6), 0.0, 1.0);
        return mix(c0, c1, smoothInterp ? smoothstep(0.0, 1.0, f) : f);
    }
    // range
    vec3 sk_range(vec3 x, float inMin, float inMax, float outMin, float outMax, float clampFlag, bool smoothInterp) {
        float d = inMax - inMin;
        vec3 t = (x - vec3(inMin)) / vec3((abs(d) < 1e-6) ? 1e-6 : d);
        t = smoothInterp ? smoothstep(vec3(0.0), vec3(1.0), t) : mix(t, clamp(t, vec3(0.0), vec3(1.0)), vec3(step(0.5, clampFlag)));
        return mix(vec3(outMin), vec3(outMax), t);
    }
    // color_correction
    vec4 sk_cc(vec4 inp, float brightness, float invert, float hue, float saturation, float gamma, float contrast, float gain, float exposure, float mask) {
        vec3 x = inp.rgb * brightness;
        x = mix(x, vec3(1.0) - x, vec3(clamp(invert, 0.0, 1.0)));
        vec4 k1 = mix(vec4(x.zy, -1.0, 2.0 / 3.0), vec4(x.yz, 0.0, -1.0 / 3.0), step(x.z, x.y));
        vec4 k2 = mix(vec4(k1.xyw, x.x), vec4(x.x, k1.yzx), step(k1.x, x.x));
        float d = k2.x - min(k2.w, k2.y);
        vec3 hsv = vec3(abs(k2.z + (k2.w - k2.y) / (6.0 * d + 1e-10)), d / (k2.x + 1e-10), k2.x);
        hsv.x = fract(hsv.x + 0.5 * hue);
        hsv.y *= max(saturation, 0.0);
        vec3 rgb = mix(vec3(1.0), clamp(abs(mod(vec3(hsv.x * 6.0) + vec3(0.0, 4.0, 2.0), vec3(6.0)) - vec3(3.0)) - vec3(1.0), vec3(0.0), vec3(1.0)), vec3(hsv.y)) * hsv.z;
        vec3 o = (pow(max(rgb, vec3(0.0)), vec3(1.0 / max(gamma, 0.01))) - vec3(0.5)) * (1.0 + contrast) + vec3(0.5);
        o *= gain * exp2(exposure);
        return vec4(mix(inp.rgb, o, vec3(clamp(mask, 0.0, 1.0))), inp.a);
    }
    // mix node: bg/fg vec4 (fg of a tride_color is vec4(color, 1)), amount already scalar
    vec4 sk_mix(vec4 bg, vec4 fg, float amount, bool multiply) {
        return mix(bg, multiply ? bg * fg : fg, vec4(clamp(amount, 0.0, 1.0)));
    }
    // image node post-processing (rgb only, alpha untouched)
    vec3 sk_img(vec3 c, float invert, float power) { return mix(c, vec3(1.0) - c, vec3(clamp(invert, 0.0, 1.0))) * power; }
    // bump (Mikkelsen derivative bump), returns tangent-space normal; h = luma(image) * bumpHeight (unclamped)
    vec3 sk_bump(float h, vec3 P, vec3 N, mat3 tbn) {
        vec3 dpdx = dFdx(P), dpdy = dFdy(P);
        vec3 r1 = cross(dpdy, N);
        float det = dot(dpdx, r1);
        float dhx = dFdx(h), dhy = dFdy(h);
        vec3 nw = (det != 0.0) ? normalize(N * abs(det) - ((r1 * dhx + cross(N, dpdx) * dhy) * sign(det))) : N;
        return normalize(inverse(tbn) * nw);
    }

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
        uint w0 = uint(tf) % cells;
        uint w1 = (w0 + 1u) % cells;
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
        float b = sk_cube(hz0, hz1, w1, f, ft - 1.0, u);
        return mix(a, b, sk_fade(ft));
    }
    float sk_fbm(vec3 p, float seed, float phase, float loopCells, float octaves, float omega, float lacunarity, bool turbulence) {
        uint h0 = sk_pcg(uint(int(floor(seed))));
        uint cells0 = uint(clamp(floor(loopCells + 0.5), 1.0, 65536.0));
        int n = int(clamp(floor(octaves + 0.5), 1.0, 16.0));
        float om = clamp(omega, 0.0, 1.0);
        float lac = clamp(lacunarity, 1.0, 8.0);
        float ph = fract(phase);
        float acc = 0.0, ss = 0.0, amp = 1.0, freq = 1.0;
        for (int i = 0; i < 16; i++) {
            if (i >= n) break;
            uint cells = cells0 << uint(i);
            uint hOct = sk_pcg(h0 + uint(i));
            float v = sk_noise4(p * freq, ph * float(cells), hOct, cells);
            acc += amp * (turbulence ? (abs(v) - 0.2372) : v);
            ss += amp * amp;
            amp *= om;
            freq *= lac;
        }
        return acc / sqrt(ss);
    }

    float sk_noise_node(vec3 p, float seed, float phase, float loopCells, float octaves, float omega, float lacunarity, float gamma, float contrast, float invert, float power, bool turbulence) {
        float v = sk_fbm(p, seed, phase, loopCells, octaves, omega, lacunarity, turbulence);
        v = turbulence ? (1.0 * v + 0.4) : (0.5 * v + 0.5);
        v = (pow(clamp(v, 0.0, 1.0), max(gamma, 0.01)) - 0.5) * (1.0 + contrast) + 0.5;
        return mix(v, 1.0 - v, clamp(invert, 0.0, 1.0)) * power;
    }
