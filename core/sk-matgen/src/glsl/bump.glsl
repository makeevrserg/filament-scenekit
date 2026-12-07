    // bump (Mikkelsen derivative bump), returns tangent-space normal; h = luma(image) * bumpHeight (unclamped)
    vec3 sk_bump(float h, vec3 P, vec3 N, mat3 tbn) {
        vec3 dpdx = dFdx(P), dpdy = dFdy(P);
        vec3 r1 = cross(dpdy, N);
        float det = dot(dpdx, r1);
        float dhx = dFdx(h), dhy = dFdy(h);
        vec3 nw = (det != 0.0) ? normalize(N * abs(det) - ((r1 * dhx + cross(N, dpdx) * dhy) * sign(det))) : N;
        return normalize(transpose(tbn) * nw);
    }

