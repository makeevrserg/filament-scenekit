    float sk_octave_amp(float omega, int i) {
        float om = clamp(omega, 0.0, 1.0);
        float amp = 1.0;
        for (int j = 0; j < i; j++) {
            amp *= om;
        }
        return amp;
    }
    float sk_turbulence_term(float amp, float v) { return amp * (abs(v) - 0.2372); }
