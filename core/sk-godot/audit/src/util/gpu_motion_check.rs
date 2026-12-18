use crate::model::{AuditSceneContext, GpuMotion};
use godot::builtin::{GString, NodePath, Variant, Vector3, varray};
use godot::classes::Node;
use godot::global::is_zero_approx;
use godot::obj::Gd;
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::{GdExt, VariantExt, format_script_text};

const GPU_MOTION_MAX_CLONES: i64 = 20000;
const GPU_RANDOM_MIN_CLONES: i64 = 256;
const ANIMATED_CURL_PARAMS: [&str; 8] = [
    "params/follow",
    "params/align",
    "params/phase",
    "params/birthSpread",
    "params/fadeIn",
    "params/fadeOut",
    "params/timeScale",
    "params/loopPeriod",
];

fn build_static_motion() -> GpuMotion {
    GpuMotion {
        is_eligible: false,
        is_static: true,
        reason: String::new(),
    }
}

fn build_gpu_motion() -> GpuMotion {
    GpuMotion {
        is_eligible: true,
        is_static: false,
        reason: String::new(),
    }
}

fn build_cpu_motion(reason: &GString) -> GpuMotion {
    GpuMotion {
        is_eligible: false,
        is_static: false,
        reason: reason.to_string(),
    }
}

fn resolve_reference_target(
    owner: &Gd<Node>,
    reference: &Variant,
) -> Result<Option<Gd<Node>>, ScriptValueError> {
    let Some(reference) = reference.to_object() else {
        return Ok(None);
    };
    if !reference.read_property("enabled").to_script_bool()? {
        return Ok(None);
    }
    let node_path = reference.read_property("node");
    if node_path.to_script_string()?.is_empty() {
        return Ok(None);
    }
    let conversion = node_path.try_to::<NodePath>();
    let path = conversion.map_err(|_| ScriptValueError::Convert {
        expected: "NodePath",
        found: node_path.get_type(),
    })?;
    Ok(owner.get_node_or_null(&path))
}

fn collect_motion_effectors(cloner: &Gd<Node>) -> Result<Vec<Gd<Node>>, ScriptValueError> {
    let references = cloner.read_property("effectors").to_script_array()?;
    let mut effectors = Vec::new();
    for reference in references.iter_shared() {
        let Some(target) = resolve_reference_target(cloner, &reference)? else {
            continue;
        };
        if target.is_sk_class("SKEffector") {
            effectors.push(target);
        }
    }
    Ok(effectors)
}

fn read_enabled_field(effector: &Gd<Node>) -> Result<bool, ScriptValueError> {
    let fields = effector.read_property("fields").to_script_array()?;
    for field in fields.iter_shared() {
        let Some(field) = field.to_object() else {
            continue;
        };
        let is_enabled = field.read_property("enabled").to_script_bool()?;
        if is_enabled && !field.read_property("node").to_script_string()?.is_empty() {
            return Ok(true);
        }
    }
    Ok(false)
}

fn read_animated_props(context: &AuditSceneContext, node: &Gd<Node>) -> Vec<String> {
    context
        .animated_props
        .get(&node.instance_id())
        .cloned()
        .unwrap_or_default()
}

fn find_disallowed_prop(
    context: &AuditSceneContext,
    node: &Gd<Node>,
    is_allowed: impl Fn(&str) -> bool,
) -> Option<String> {
    read_animated_props(context, node)
        .into_iter()
        .find(|prop| !is_allowed(prop))
}

fn is_curl_animatable(prop: &str) -> bool {
    ANIMATED_CURL_PARAMS
        .iter()
        .any(|allowed| prop == *allowed || prop.starts_with(&format!("{allowed}/")))
}

fn is_random_animatable(prop: &str) -> bool {
    prop.starts_with("params/")
}

fn check_effector_chain(
    cloner: &Gd<Node>,
    count: i64,
    effectors: &[Gd<Node>],
    cloner_props: &[String],
) -> Result<Option<GpuMotion>, ScriptValueError> {
    let mode = cloner.read_property("mode");
    if !mode.compare_text("grid")? {
        let template = "distribution mode '%s' is CPU-only (only 'grid' supports GPU motion)";
        let reason = format_script_text(template, &varray![&mode])?;
        return Ok(Some(build_cpu_motion(&reason)));
    }
    if count > GPU_MOTION_MAX_CLONES {
        let template = "%d instances exceeds GPU motion limit (%d)";
        let reason = format_script_text(template, &varray![count, GPU_MOTION_MAX_CLONES])?;
        return Ok(Some(build_cpu_motion(&reason)));
    }
    let animated = cloner_props
        .iter()
        .find(|prop| !prop.starts_with("cloner/distribution/size"));
    if let Some(prop) = animated {
        let template = "cloner animates '%s' (only cloner/distribution/size fits GPU motion)";
        let reason = format_script_text(template, &varray![&GString::from(prop)])?;
        return Ok(Some(build_cpu_motion(&reason)));
    }
    for effector in effectors {
        if read_enabled_field(effector)? {
            let template = "effector '%s' has an enabled field";
            let reason = format_script_text(template, &varray![&effector.get_name()])?;
            return Ok(Some(build_cpu_motion(&reason)));
        }
        let effector_type = effector.read_property("type");
        let is_supported = effector_type.compare_text("attract")?
            || effector_type.compare_text("curl")?
            || effector_type.compare_text("random")?;
        if !is_supported {
            let template = "effector '%s' has unsupported type '%s'";
            let values = varray![&effector.get_name(), &effector_type];
            let reason = format_script_text(template, &values)?;
            return Ok(Some(build_cpu_motion(&reason)));
        }
    }
    Ok(None)
}

fn check_attract(
    attract: &Gd<Node>,
    context: &AuditSceneContext,
) -> Result<Option<GpuMotion>, ScriptValueError> {
    let spread = attract.read_property("params/spread").to_script_float()?;
    if !is_zero_approx(spread) {
        let template = "attract effector '%s' has spread=%.2f (must be 0)";
        let reason = format_script_text(template, &varray![&attract.get_name(), spread])?;
        return Ok(Some(build_cpu_motion(&reason)));
    }
    let disallowed = find_disallowed_prop(context, attract, |prop| {
        prop == "params/strength" || prop.starts_with("params/point")
    });
    let Some(prop) = disallowed else {
        return Ok(None);
    };
    let template = "attract effector '%s' animates unsupported property '%s'";
    let values = varray![&attract.get_name(), &GString::from(&prop)];
    let reason = format_script_text(template, &values)?;
    Ok(Some(build_cpu_motion(&reason)))
}

fn check_animated_effector(
    effector: &Gd<Node>,
    label: &str,
    context: &AuditSceneContext,
    is_allowed: impl Fn(&str) -> bool,
) -> Result<Option<GpuMotion>, ScriptValueError> {
    let Some(prop) = find_disallowed_prop(context, effector, is_allowed) else {
        return Ok(None);
    };
    let template = format!("{label} effector '%s' animates unsupported property '%s'");
    let values = varray![&effector.get_name(), &GString::from(&prop)];
    let reason = format_script_text(&template, &values)?;
    Ok(Some(build_cpu_motion(&reason)))
}

fn check_random_count(count: i64) -> Result<GpuMotion, ScriptValueError> {
    if count < GPU_RANDOM_MIN_CLONES {
        let template = "random-only cloner under %d instances runs on CPU";
        let reason = format_script_text(template, &varray![GPU_RANDOM_MIN_CLONES])?;
        return Ok(build_cpu_motion(&reason));
    }
    Ok(build_gpu_motion())
}

fn check_single(
    only: &Gd<Node>,
    count: i64,
    context: &AuditSceneContext,
) -> Result<Option<GpuMotion>, ScriptValueError> {
    let only_type = only.read_property("type");
    if only_type.compare_text("curl")? {
        let rejection = check_animated_effector(only, "curl", context, is_curl_animatable)?;
        return Ok(Some(rejection.unwrap_or_else(build_gpu_motion)));
    }
    if only_type.compare_text("random")? {
        let rejection = check_animated_effector(only, "random", context, is_random_animatable)?;
        if let Some(rejection) = rejection {
            return Ok(Some(rejection));
        }
        return check_random_count(count).map(Some);
    }
    Ok(None)
}

fn read_vector3_or_zero(effector: &Gd<Node>, property: &str) -> Vector3 {
    effector
        .read_property(property)
        .try_to::<Vector3>()
        .unwrap_or(Vector3::ZERO)
}

fn check_random_pair(
    first: &Gd<Node>,
    second: &Gd<Node>,
    has_attract: bool,
    count: i64,
    cloner_props: &[String],
    context: &AuditSceneContext,
) -> Result<GpuMotion, ScriptValueError> {
    if has_attract {
        let reason = GString::from("attract cannot be combined with two random effectors on GPU");
        return Ok(build_cpu_motion(&reason));
    }
    if !cloner_props.is_empty() {
        let template = "animated cloner cannot combine with scale-only pre-random on GPU";
        let reason = GString::from(template);
        return Ok(build_cpu_motion(&reason));
    }
    let position = read_vector3_or_zero(first, "params/position");
    let rotation = read_vector3_or_zero(first, "params/rotation");
    if position != Vector3::ZERO || rotation != Vector3::ZERO {
        let template = "first random effector '%s' has non-zero position/rotation (only scale-only pre-random fits GPU motion)";
        let reason = format_script_text(template, &varray![&first.get_name()])?;
        return Ok(build_cpu_motion(&reason));
    }
    if let Some(prop) = find_disallowed_prop(context, first, |_prop| false) {
        let template = "pre-random effector '%s' animates '%s' (must be static for GPU motion)";
        let values = varray![&first.get_name(), &GString::from(&prop)];
        let reason = format_script_text(template, &values)?;
        return Ok(build_cpu_motion(&reason));
    }
    let rejection = check_animated_effector(second, "random", context, is_random_animatable)?;
    if let Some(rejection) = rejection {
        return Ok(rejection);
    }
    check_random_count(count)
}

fn check_pair(
    first: &Gd<Node>,
    second: &Gd<Node>,
    has_attract: bool,
    count: i64,
    cloner_props: &[String],
    context: &AuditSceneContext,
) -> Result<Option<GpuMotion>, ScriptValueError> {
    let first_type = first.read_property("type");
    let second_type = second.read_property("type");
    if first_type.compare_text("curl")? && second_type.compare_text("random")? {
        let curl_rejection = check_animated_effector(first, "curl", context, is_curl_animatable)?;
        if let Some(rejection) = curl_rejection {
            return Ok(Some(rejection));
        }
        let rejection = check_animated_effector(second, "random", context, is_random_animatable)?;
        return Ok(Some(rejection.unwrap_or_else(build_gpu_motion)));
    }
    if first_type.compare_text("random")? && second_type.compare_text("random")? {
        let motion = check_random_pair(first, second, has_attract, count, cloner_props, context)?;
        return Ok(Some(motion));
    }
    Ok(None)
}

fn format_chain_mismatch(effectors: &[Gd<Node>]) -> Result<GpuMotion, ScriptValueError> {
    let types = effectors
        .iter()
        .map(|effector| effector.read_property("type").to_script_string())
        .collect::<Result<Vec<String>, ScriptValueError>>()?;
    let template = "effector chain [%s] does not match GPU motion patterns";
    let reason = format_script_text(template, &varray![&GString::from(&types.join(", "))])?;
    Ok(build_cpu_motion(&reason))
}

pub(crate) fn check_gpu_motion(
    cloner: &Gd<Node>,
    count: i64,
    context: &AuditSceneContext,
) -> Result<GpuMotion, ScriptValueError> {
    if count == 0 {
        return Ok(build_static_motion());
    }
    let effectors = collect_motion_effectors(cloner)?;
    let Some((first, others)) = effectors.split_first() else {
        return Ok(build_static_motion());
    };
    let cloner_props = read_animated_props(context, cloner);
    if let Some(rejection) = check_effector_chain(cloner, count, &effectors, &cloner_props)? {
        return Ok(rejection);
    }
    let has_attract = first.read_property("type").compare_text("attract")?;
    if has_attract && let Some(rejection) = check_attract(first, context)? {
        return Ok(rejection);
    }
    let rest = if has_attract {
        others
    } else {
        effectors.as_slice()
    };
    let decision = match rest {
        [only] => check_single(only, count, context)?,
        [pair_first, pair_second] => check_pair(
            pair_first,
            pair_second,
            has_attract,
            count,
            &cloner_props,
            context,
        )?,
        _ => None,
    };
    match decision {
        Some(motion) => Ok(motion),
        None => format_chain_mismatch(&effectors),
    }
}
