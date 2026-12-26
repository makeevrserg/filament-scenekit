use crate::emit::model::SceneVariants;

pub(crate) fn format_variant_filter(variants: SceneVariants, lit: bool) -> String {
    let mut filtered = vec!["skinning", "stereo"];
    if !lit || !variants.has_shadows {
        filtered.push("shadowReceiver");
    }
    if !lit || !variants.has_vsm {
        filtered.push("vsm");
    }
    if !lit || !variants.has_ssr {
        filtered.push("ssr");
    }
    if !variants.has_fog {
        filtered.push("fog");
    }
    if !variants.has_motion_vectors {
        filtered.push("motionVectors");
    }
    format!("[ {} ]", filtered.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: SceneVariants = SceneVariants {
        has_shadows: true,
        has_vsm: true,
        has_ssr: true,
        has_fog: true,
        has_motion_vectors: true,
    };
    const NONE: SceneVariants = SceneVariants {
        has_shadows: false,
        has_vsm: false,
        has_ssr: false,
        has_fog: false,
        has_motion_vectors: false,
    };

    #[test]
    fn lit_keeps_enabled_variants() {
        assert_eq!(format_variant_filter(ALL, true), "[ skinning, stereo ]");
    }

    #[test]
    fn lit_filters_disabled_variants() {
        assert_eq!(
            format_variant_filter(NONE, true),
            "[ skinning, stereo, shadowReceiver, vsm, ssr, fog, motionVectors ]"
        );
    }

    #[test]
    fn unlit_always_filters_lighting_variants() {
        assert_eq!(
            format_variant_filter(ALL, false),
            "[ skinning, stereo, shadowReceiver, vsm, ssr ]"
        );
    }

    #[test]
    fn unlit_filters_fog_and_motion_vectors_when_disabled() {
        assert_eq!(
            format_variant_filter(NONE, false),
            "[ skinning, stereo, shadowReceiver, vsm, ssr, fog, motionVectors ]"
        );
    }
}
