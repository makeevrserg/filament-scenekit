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
    if !variants.has_taa {
        filtered.push("motionVectors");
    }
    format!("[ {} ]", filtered.join(", "))
}
