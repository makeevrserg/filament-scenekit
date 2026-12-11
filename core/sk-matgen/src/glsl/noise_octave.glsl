    float sk_noise_octave(vec3 p, float seed, float phase, float loopCells, float lacunarity, int i) {
        uint h0 = sk_pcg(uint(int(floor(seed))));
        uint cells = uint(clamp(floor(loopCells + 0.5), 1.0, 65536.0)) << uint(i);
        uint hOct = sk_pcg(h0 + uint(i));
        float lac = clamp(lacunarity, 1.0, 8.0);
        float freq = 1.0;
        for (int j = 0; j < i; j++) {
            freq *= lac;
        }
        return sk_noise4(p * freq, fract(phase) * float(cells), hOct, cells);
    }
