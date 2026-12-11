    int sk_mo_perm(int i) {
        return SK_MO_PERM[i & 255];
    }

    highp float sk_mo_fade(highp float t) {
        return t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    }

    highp float sk_mo_lerp(highp float t, highp float a, highp float b) {
        return a + t * (b - a);
    }

    highp float sk_mo_grad(int hash, highp float x, highp float y, highp float z) {
        int h = hash & 15;
        highp float u = h < 8 ? x : y;
        highp float v = h < 4 ? y : ((h == 12 || h == 14) ? x : z);
        return ((h & 1) == 0 ? u : -u) + ((h & 2) == 0 ? v : -v);
    }

    highp float sk_mo_noise3(highp vec3 p) {
        highp vec3 f = floor(p);
        highp vec3 r = p - f;
        int xi = int(f.x) & 255;
        int yi = int(f.y) & 255;
        int zi = int(f.z) & 255;
        highp float u = sk_mo_fade(r.x);
        highp float v = sk_mo_fade(r.y);
        highp float w = sk_mo_fade(r.z);
        int a = sk_mo_perm(xi) + yi;
        int aa = sk_mo_perm(a) + zi;
        int ab = sk_mo_perm(a + 1) + zi;
        int b = sk_mo_perm(xi + 1) + yi;
        int ba = sk_mo_perm(b) + zi;
        int bb = sk_mo_perm(b + 1) + zi;
        highp float x0 = sk_mo_lerp(u, sk_mo_grad(sk_mo_perm(aa), r.x, r.y, r.z), sk_mo_grad(sk_mo_perm(ba), r.x - 1.0, r.y, r.z));
        highp float x1 = sk_mo_lerp(u, sk_mo_grad(sk_mo_perm(ab), r.x, r.y - 1.0, r.z), sk_mo_grad(sk_mo_perm(bb), r.x - 1.0, r.y - 1.0, r.z));
        highp float x2 = sk_mo_lerp(u, sk_mo_grad(sk_mo_perm(aa + 1), r.x, r.y, r.z - 1.0), sk_mo_grad(sk_mo_perm(ba + 1), r.x - 1.0, r.y, r.z - 1.0));
        highp float x3 = sk_mo_lerp(u, sk_mo_grad(sk_mo_perm(ab + 1), r.x, r.y - 1.0, r.z - 1.0), sk_mo_grad(sk_mo_perm(bb + 1), r.x - 1.0, r.y - 1.0, r.z - 1.0));
        return sk_mo_lerp(w, sk_mo_lerp(v, x0, x1), sk_mo_lerp(v, x2, x3));
    }

    highp float sk_mo_fbm(highp vec3 p, int octaves) {
        highp float sum = 0.0;
        highp float norm = 0.0;
        highp float amplitude = 1.0;
        highp float frequency = 1.0;
        for (int i = 0; i < max(octaves, 1); i++) {
            sum += amplitude * sk_mo_noise3(vec3(p.x * frequency, p.y * frequency, p.z * frequency));
            norm += amplitude;
            amplitude *= 0.5;
            frequency *= 2.0;
        }
        return norm > 0.0 ? sum / norm : 0.0;
    }

    highp float sk_mo_dot(highp vec3 a, highp vec3 b) {
        return a.x * b.x + a.y * b.y + a.z * b.z;
    }

    highp vec3 sk_mo_cross(highp vec3 a, highp vec3 b) {
        return vec3(a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x);
    }

    bool sk_mo_normalize(highp vec3 a, out highp vec3 normal) {
        highp float len = sqrt(sk_mo_dot(a, a));
        normal = a * (1.0 / len);
        return len > 1e-12;
    }

    highp vec4 sk_mo_qmul(highp vec4 a, highp vec4 o) {
        return vec4(
            a.w * o.x + a.x * o.w + a.y * o.z - a.z * o.y,
            a.w * o.y - a.x * o.z + a.y * o.w + a.z * o.x,
            a.w * o.z + a.x * o.y - a.y * o.x + a.z * o.w,
            a.w * o.w - a.x * o.x - a.y * o.y - a.z * o.z);
    }

    highp vec4 sk_mo_qnormalized(highp vec4 q) {
        highp float len = sqrt(q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w);
        if (len < 1e-12) return vec4(0.0, 0.0, 0.0, 1.0);
        return vec4(q.x / len, q.y / len, q.z / len, q.w / len);
    }

    highp vec4 sk_mo_axis_angle(highp vec3 axis, highp float radians) {
        highp float half_angle = radians * 0.5;
        return vec4(axis * sin(half_angle), cos(half_angle));
    }

    highp vec4 sk_mo_from_to(highp vec3 from, highp vec3 to) {
        highp float d = sk_mo_dot(from, to);
        if (d < -0.999999) {
            highp vec3 axis;
            if (!sk_mo_normalize(sk_mo_cross(vec3(1.0, 0.0, 0.0), from), axis) && !sk_mo_normalize(sk_mo_cross(vec3(0.0, 1.0, 0.0), from), axis)) {
                axis = vec3(0.0, 0.0, 1.0);
            }
            return sk_mo_axis_angle(axis, SK_MO_PI);
        }
        return sk_mo_qnormalized(vec4(sk_mo_cross(from, to), 1.0 + d));
    }

    highp vec4 sk_mo_slerp_identity(highp vec4 q, highp float t) {
        return sk_mo_qnormalized(vec4(q.x * t, q.y * t, q.z * t, 1.0 + (q.w - 1.0) * t));
    }

    highp vec4 sk_mo_euler(highp vec3 degrees) {
        if (degrees == vec3(0.0)) return vec4(0.0, 0.0, 0.0, 1.0);
        highp vec4 x = sk_mo_axis_angle(vec3(1.0, 0.0, 0.0), degrees.x * SK_MO_RADIANS_PER_DEGREE);
        highp vec4 y = sk_mo_axis_angle(vec3(0.0, 1.0, 0.0), degrees.y * SK_MO_RADIANS_PER_DEGREE);
        highp vec4 z = sk_mo_axis_angle(vec3(0.0, 0.0, 1.0), degrees.z * SK_MO_RADIANS_PER_DEGREE);
        return sk_mo_qmul(sk_mo_qmul(x, y), z);
    }

    highp mat3 sk_mo_basis(highp vec4 q) {
        return mat3(
            vec3(1.0 - 2.0 * (q.y * q.y + q.z * q.z), 2.0 * (q.x * q.y + q.z * q.w), 2.0 * (q.x * q.z - q.y * q.w)),
            vec3(2.0 * (q.x * q.y - q.z * q.w), 1.0 - 2.0 * (q.x * q.x + q.z * q.z), 2.0 * (q.y * q.z + q.x * q.w)),
            vec3(2.0 * (q.x * q.z + q.y * q.w), 2.0 * (q.y * q.z - q.x * q.w), 1.0 - 2.0 * (q.x * q.x + q.y * q.y)));
    }

    highp vec4 sk_mo_uniform(int slot) {
        return materialParams.motion[slot];
    }

    highp vec4 sk_mo_texel(int texel, int row) {
        return texelFetch(materialParams_instanceTransforms, ivec2(texel, row), 0);
    }

    highp float sk_mo_axis(highp float index, highp float count, highp float size) {
        return count <= 1.0 ? 0.0 : index * size / (count - 1.0) - size / 2.0;
    }

    highp float sk_mo_ramp(highp float x, highp float width) {
        if (width <= 0.0) return 1.0;
        highp float s = clamp(x / width, 0.0, 1.0);
        return s * s * (3.0 - 2.0 * s);
    }

    highp vec3 sk_mo_curl(int row, highp vec3 rest, highp vec4 grid, highp vec4 birth, inout highp vec3 position, inout highp vec4 rotation) {
        highp vec4 timing = sk_mo_uniform(SK_MO_CURL_TIME);
        highp vec4 life = sk_mo_uniform(SK_MO_CURL_LIFE);
        highp vec4 follow = sk_mo_uniform(SK_MO_CURL_FOLLOW);
        highp float u = fract(timing.y + timing.z * birth.x + grid.w * timing.x);
        highp float fade = 0.0;
        highp float arc = 0.0;
        if (follow.z > 0.5) {
            fade = 1.0;
            arc = life.w * life.x * (1.0 - cos(SK_MO_TAU * u)) / 4.0;
        } else if (life.x > 0.0 && u < life.x) {
            highp float age = u / life.x;
            fade = sk_mo_ramp(age, life.y) * sk_mo_ramp(1.0 - age, life.z);
            arc = life.w * u;
        }
        highp float factor = (1.0 + (fade - 1.0)) * timing.w;
        if (!(timing.w > 0.0 && fade > 0.0)) return vec3(factor);
        int len = int(birth.y + 0.5);
        highp vec3 point;
        highp vec3 dir;
        bool has_dir;
        if (len < 2 || arc <= 0.0) {
            point = sk_mo_texel(SK_MO_TEXEL_PATH, row).xyz;
            has_dir = len >= 2 && sk_mo_normalize(sk_mo_texel(SK_MO_TEXEL_PATH + 1, row).xyz - point, dir);
        } else {
            highp float f = min(arc / SK_MO_STEP, float(len - 1));
            int k = min(int(floor(f)), len - 2);
            highp vec3 a = sk_mo_texel(SK_MO_TEXEL_PATH + k, row).xyz;
            highp vec3 tangent = sk_mo_texel(SK_MO_TEXEL_PATH + k + 1, row).xyz - a;
            point = a + tangent * (f - float(k));
            has_dir = sk_mo_normalize(tangent, dir);
        }
        position = position + (point - rest) * follow.x;
        if (follow.y > 0.0 && has_dir) {
            highp vec4 turn = sk_mo_from_to(sk_mo_uniform(SK_MO_CURL_AXIS).xyz, dir);
            rotation = sk_mo_qmul(sk_mo_slerp_identity(turn, min(follow.y, 1.0)), rotation);
        }
        return vec3(factor);
    }

    highp float sk_mo_channel(highp float weight, highp vec3 base, int slot, int octaves) {
        return weight != 0.0 ? sk_mo_fbm(base + sk_mo_uniform(SK_MO_RANDOM_OFFSETS + slot).xyz, octaves) : 0.0;
    }

    highp mat4 sk_motion_matrix(int row) {
        highp vec4 grid = sk_mo_texel(SK_MO_TEXEL_GRID, row);
        highp vec4 birth = sk_mo_texel(SK_MO_TEXEL_BIRTH, row);
        highp vec4 size = sk_mo_uniform(SK_MO_GRID_SIZE);
        highp vec4 count = sk_mo_uniform(SK_MO_GRID_COUNT);
        highp vec3 rest = vec3(sk_mo_axis(grid.x, count.x, size.x), sk_mo_axis(grid.y, count.y, size.y), sk_mo_axis(grid.z, count.z, size.z));
        highp vec4 attract = sk_mo_uniform(SK_MO_ATTRACT);
        highp vec3 position = rest + (attract.xyz - rest) * attract.w;
        highp vec4 rotation = vec4(0.0, 0.0, 0.0, 1.0);
        highp vec3 euler = vec3(0.0);
        highp vec3 scale = sk_mo_curl(row, rest, grid, birth, position, rotation);
        highp vec4 random = sk_mo_uniform(SK_MO_RANDOM_POSITION);
        if (random.w != 0.0) {
            highp vec4 turn = sk_mo_uniform(SK_MO_RANDOM_ROTATION);
            highp vec4 lane = sk_mo_uniform(SK_MO_RANDOM_BASE);
            int octaves = int(sk_mo_uniform(SK_MO_RANDOM_OCTAVES).x + 0.5);
            highp vec3 base = position * lane.w + lane.xyz;
            highp vec3 shift = vec3(sk_mo_channel(random.x, base, 0, octaves), sk_mo_channel(random.y, base, 1, octaves), sk_mo_channel(random.z, base, 2, octaves));
            highp vec3 spin = vec3(sk_mo_channel(turn.x, base, 3, octaves), sk_mo_channel(turn.y, base, 4, octaves), sk_mo_channel(turn.z, base, 5, octaves));
            highp float grow = sk_mo_channel(turn.w, base, 6, octaves);
            position = position + (random.xyz * shift) * random.w;
            euler = euler + (turn.xyz * spin) * random.w;
            scale = scale * max(1.0 + turn.w * grow * random.w, 0.0);
        }
        highp mat3 basis = sk_mo_basis(sk_mo_qmul(sk_mo_euler(euler), rotation));
        highp mat4 clone = mat4(vec4(basis[0] * scale.x, 0.0), vec4(basis[1] * scale.y, 0.0), vec4(basis[2] * scale.z, 0.0), vec4(position, 1.0));
        highp vec4 o0 = sk_mo_texel(SK_MO_TEXEL_ORIENTATION, row);
        highp vec4 o1 = sk_mo_texel(SK_MO_TEXEL_ORIENTATION + 1, row);
        highp vec4 o2 = sk_mo_texel(SK_MO_TEXEL_ORIENTATION + 2, row);
        highp mat4 orientation = mat4(vec4(o0.x, o1.x, o2.x, 0.0), vec4(o0.y, o1.y, o2.y, 0.0), vec4(o0.z, o1.z, o2.z, 0.0), vec4(o0.w, o1.w, o2.w, 1.0));
        highp mat4 m = clone * orientation;
        highp vec3 module_scale = sk_mo_uniform(SK_MO_MODULE_SCALE).xyz;
        m[0] *= module_scale.x;
        m[1] *= module_scale.y;
        m[2] *= module_scale.z;
        return m;
    }
