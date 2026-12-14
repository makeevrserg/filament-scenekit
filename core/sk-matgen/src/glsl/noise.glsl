    float sk_fbm_acc(vec3 p, float seed, float phase, float loopCells, float octaves, float omega, float lacunarity, bool turbulence, int i0, int i1) {
        uint h0 = sk_pcg(uint(int(floor(seed))));
        uint cells0 = uint(clamp(floor(loopCells + 0.5), 1.0, 65536.0));
        int n = min(sk_octaves(octaves), i1);
        float om = clamp(omega, 0.0, 1.0);
        float lac = clamp(lacunarity, 1.0, 8.0);
        float ph = fract(phase);
        float acc = 0.0, amp = 1.0, freq = 1.0;
        for (int i = 0; i < 16; i++) {
            if (i >= n) break;
            if (i >= i0) {
                uint cells = cells0 << uint(i);
                uint hOct = sk_pcg(h0 + uint(i));
                float v = sk_noise4(p * freq, ph * float(cells), hOct, cells);
                acc += amp * (turbulence ? (abs(v) - 0.2372) : v);
            }
            amp *= om;
            freq *= lac;
        }
        return acc;
    }
