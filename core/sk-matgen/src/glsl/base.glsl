    const vec3 SK_LUMA = vec3(0.2126, 0.7152, 0.0722);
    float sk_luma(vec3 c) { return clamp(dot(c, SK_LUMA), 0.0, 1.0); }

    vec3 sk_xf3(vec3 p, vec3 scale, vec3 rotDeg, vec3 translation) {
        vec3 d = p - translation;
        if (any(notEqual(rotDeg, vec3(0.0)))) {
            vec3 r = radians(rotDeg);
            float cx = cos(r.x), sx = sin(r.x), cy = cos(r.y), sy = sin(r.y), cz = cos(r.z), sz = sin(r.z);
            mat3 Rx = mat3(vec3(1.0, 0.0, 0.0), vec3(0.0, cx, -sx), vec3(0.0, sx, cx));
            mat3 Ry = mat3(vec3(cy, 0.0, sy), vec3(0.0, 1.0, 0.0), vec3(-sy, 0.0, cy));
            mat3 Rz = mat3(vec3(cz, -sz, 0.0), vec3(sz, cz, 0.0), vec3(0.0, 0.0, 1.0));
            d = Rx * (Ry * (Rz * d));
        }
        return d / (max(abs(scale), vec3(1e-6)) * (step(vec3(0.0), scale) * 2.0 - vec3(1.0)));
    }
    vec2 sk_xf2(vec2 uv, vec3 scale, vec3 rotDeg, vec3 translation) {
        vec2 d = (uv - vec2(0.5)) - translation.xy;
        if (rotDeg.z != 0.0) {
            float a = radians(rotDeg.z);
            float c = cos(a), s = sin(a);
            d = mat2(vec2(c, -s), vec2(s, c)) * d;
        }
        vec2 sc = scale.xy;
        return d / (max(abs(sc), vec2(1e-6)) * (step(vec2(0.0), sc) * 2.0 - vec2(1.0))) + vec2(0.5);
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
    vec3 sk_step(float t, vec3 prev, float p0, float p1, vec3 c1, bool smoothInterp) {
        float f = clamp((t - p0) / max(p1 - p0, 1e-6), 0.0, 1.0);
        return mix(prev, c1, smoothInterp ? smoothstep(0.0, 1.0, f) : f);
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
    // mix node: bg/fg vec4 (fg of a scenekit_color is vec4(color, 1)), amount already scalar
    vec4 sk_mix(vec4 bg, vec4 fg, float amount, bool multiply) {
        return mix(bg, multiply ? bg * fg : fg, vec4(clamp(amount, 0.0, 1.0)));
    }
    // image node post-processing (rgb only, alpha untouched)
    vec3 sk_img(vec3 c, float invert, float power) { return mix(c, vec3(1.0) - c, vec3(clamp(invert, 0.0, 1.0))) * power; }
