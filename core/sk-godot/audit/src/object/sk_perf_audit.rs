#![expect(
    clippy::disallowed_types,
    reason = "godot_api macro expansion emits sibling items referencing std::sync::Mutex"
)]

use crate::model::{
    AuditSceneContext, AuditedScene, ClonerStats, FindingSeverity, MaterialAnalysis,
};
use crate::util::{
    analyze_material_graph, build_empty_scene_context, build_finding, build_render_toggle,
    collect_mesh_materials, collect_scene_context, compare_findings, compute_cloner_stats,
    estimate_mesh_tris, estimate_sphere_verts, format_summary_text, format_warning_text,
    has_child_deformer, read_audited_scene, read_instanced_source_mesh, resolve_material_label,
};
use godot::builtin::{
    AnyArray, AnyDictionary, Array, GString, PackedStringArray, VarArray, VarDictionary, Variant,
    VariantType, Vector2i, varray,
};
use godot::classes::{Node, Object, Texture2D};
use godot::global::godot_error;
use godot::meta::ToGodot;
use godot::obj::{Gd, InstanceId};
use godot::register::{GodotClass, godot_api};
use sk_core::audit::model::{GradientAxis, TextureFinding};
use sk_godot_block::model::BlockNode;
use sk_godot_block::util::classify_block_node;
use sk_godot_environment::resource::SkRenderSettings;
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::{
    AnyArrayExt, AnyDictionaryExt, GdExt, VarDictionaryExt, VariantExt, format_script_text,
    insert_entry,
};
use std::collections::{HashMap, HashSet};
use std::ops::{Div, Mul};

#[derive(GodotClass)]
#[class(tool, no_init, base = RefCounted, rename = SKPerfAudit)]
pub struct SkPerfAudit {
    findings: Vec<VarDictionary>,
    by_node: VarDictionary,
    summary: AuditSummary,
    seen_textures: HashSet<InstanceId>,
    seen_materials: HashSet<InstanceId>,
    reported_intrinsic: HashSet<InstanceId>,
    material_cache: HashMap<InstanceId, MaterialAnalysis>,
    texture_audit_cache: HashMap<InstanceId, Vec<TextureFinding>>,
}

impl SkPerfAudit {
    fn new() -> Self {
        Self {
            findings: Vec::new(),
            by_node: VarDictionary::new(),
            summary: AuditSummary {
                static_tris: 0,
                cloner_tris: 0,
                gpu_instances: 0,
                cpu_instances: 0,
                max_frag_octaves: 0,
                light_count: 0,
                texture_count: 0,
                est_astc_bytes: 0,
                transparent_meshes: 0,
            },
            seen_textures: HashSet::new(),
            seen_materials: HashSet::new(),
            reported_intrinsic: HashSet::new(),
            material_cache: HashMap::new(),
            texture_audit_cache: HashMap::new(),
        }
    }

    pub fn audit_block(block: &Gd<Node>, scene: Option<Gd<Node>>) -> Array<VarDictionary> {
        match classify_block_node(block) {
            Some(BlockNode::Mesh(_)) => Self::audit_mesh(Some(block.clone()), scene),
            Some(BlockNode::Cloner(_)) => Self::audit_cloner(Some(block.clone()), scene),
            Some(BlockNode::Light(_)) => Self::audit_light(Some(block.clone())),
            Some(BlockNode::LSystem(_)) => Self::audit_lsystem(Some(block.clone())),
            Some(BlockNode::Field(_) | BlockNode::Deformer(_) | BlockNode::Effector(_)) | None => {
                Array::new()
            }
        }
    }

    fn append_findings(&mut self, items: Vec<VarDictionary>) {
        for entry in items {
            let owner = entry.resolve_entry("node", Variant::nil());
            self.findings.push(entry.clone());
            if owner.is_nil() {
                continue;
            }
            let existing = self
                .by_node
                .get(&owner)
                .and_then(|list| list.try_to::<VarArray>().ok());
            let mut list = existing.unwrap_or_else(|| {
                let list = VarArray::new();
                self.by_node.set(&owner, &list.to_variant());
                list
            });
            list.push(&entry.to_variant());
        }
    }

    fn resolve_material_analysis(
        &mut self,
        material: &Gd<Object>,
    ) -> Result<MaterialAnalysis, ScriptValueError> {
        if let Some(analysis) = self.material_cache.get(&material.instance_id()) {
            return Ok(analysis.clone());
        }
        let analysis = analyze_material_graph(material, &mut self.texture_audit_cache)?;
        self.material_cache
            .insert(material.instance_id(), analysis.clone());
        Ok(analysis)
    }

    fn accumulate_textures(&mut self, textures: &[Gd<Texture2D>]) {
        for texture in textures {
            if !self.seen_textures.insert(texture.instance_id()) {
                continue;
            }
            let area = i64::from(texture.get_width()) * i64::from(texture.get_height());
            self.summary.texture_count += 1;
            self.summary.est_astc_bytes += (area as f64).mul(1.333).round() as i64;
        }
    }

    fn record_material_totals(&mut self, analysis: &MaterialAnalysis) {
        if analysis.frag_octaves > self.summary.max_frag_octaves {
            self.summary.max_frag_octaves = analysis.frag_octaves;
        }
        self.accumulate_textures(&analysis.textures);
    }

    fn audit_sphere_density(
        mesh: &Gd<Node>,
        sphere: &Gd<Object>,
        mesh_tris: i64,
    ) -> Result<Vec<VarDictionary>, ScriptValueError> {
        let has_deformer = has_child_deformer(mesh);
        let segments = sphere.read_property("segments").to_script_int()?;
        if segments >= Self::EXTREME_SPHERE_MAX_SEGMENTS {
            let message = format_script_text(
                "Sphere '%s' has segments=%d (%d tris)",
                &varray![&mesh.get_name(), segments, mesh_tris],
            )?;
            return Ok(vec![build_finding(
                FindingSeverity::High,
                mesh,
                "extreme_dense_sphere",
                message,
                GString::from(
                    "Lower segments to 32-64; dense spheres bottleneck mobile vertex and fragment stages",
                ),
            )]);
        }
        if !has_deformer && segments >= Self::UNDEFORMED_SPHERE_MAX_SEGMENTS {
            let message = format_script_text(
                "Undeformed sphere '%s' has segments=%d (%d tris)",
                &varray![&mesh.get_name(), segments, mesh_tris],
            )?;
            return Ok(vec![build_finding(
                FindingSeverity::Med,
                mesh,
                "dense_sphere",
                message,
                GString::from(
                    "Lower segments to 24-48 unless a bend deformer requires extra density",
                ),
            )]);
        }
        if has_deformer && segments >= Self::DEFORMED_SPHERE_INFO_SEGMENTS {
            let vertices = estimate_sphere_verts(segments);
            let message = format_script_text(
                "Deformed sphere '%s' has segments=%d (%d verts recomputed on CPU when deformer animates)",
                &varray![&mesh.get_name(), segments, vertices],
            )?;
            return Ok(vec![build_finding(
                FindingSeverity::Low,
                mesh,
                "deformed_dense_sphere",
                message,
                GString::from(
                    "Keep deformer static when idle or verify bend angle requires this density",
                ),
            )]);
        }
        Ok(Vec::new())
    }

    fn audit_mesh_geometry(
        mesh: &Gd<Node>,
        mesh_tris: i64,
    ) -> Result<Vec<VarDictionary>, ScriptValueError> {
        let Some(datablock) = mesh.read_property("datablock").to_object() else {
            return Ok(Vec::new());
        };
        if datablock.is_sk_class("SKSphere") {
            return Self::audit_sphere_density(mesh, &datablock, mesh_tris);
        }
        let is_imported = datablock.is_sk_class("SKImportedMesh");
        if !is_imported || mesh_tris <= Self::MESH_MAX_TRIS {
            return Ok(Vec::new());
        }
        let values = varray![&mesh.get_name(), mesh_tris, Self::MESH_MAX_TRIS];
        let message = format_script_text(
            "Imported mesh '%s' has %d triangles (recommended <= %d)",
            &values,
        )?;
        Ok(vec![build_finding(
            FindingSeverity::Med,
            mesh,
            "dense_imported_mesh",
            message,
            GString::from("Decimate geometry before export if silhouette allows"),
        )])
    }

    fn audit_hidden_mesh(
        mesh: &Gd<Node>,
        context: &AuditSceneContext,
        mesh_tris: i64,
    ) -> Result<Option<VarDictionary>, ScriptValueError> {
        if mesh.read_property("visible").to_script_bool()? {
            return Ok(None);
        }
        if read_instanced_source_mesh(mesh, context)? {
            return Ok(None);
        }
        if context.animated_nodes.contains(&mesh.instance_id()) || mesh_tris <= 0 {
            return Ok(None);
        }
        let message = format_script_text(
            "Hidden mesh '%s' (%d tris) is unused by cloners, L-systems, or animations",
            &varray![&mesh.get_name(), mesh_tris],
        )?;
        Ok(Some(build_finding(
            FindingSeverity::Low,
            mesh,
            "unused_hidden_mesh",
            message,
            GString::from(
                "Clear its datablock or delete it before export to avoid bundling dead geometry",
            ),
        )))
    }

    fn audit_coarse_plane(owner: &Gd<Node>) -> Result<Option<VarDictionary>, ScriptValueError> {
        let datablock = owner.read_property("datablock");
        let Some(plane) = datablock.to_object() else {
            return Ok(None);
        };
        let segments_value = plane.read_property("segments");
        let conversion = segments_value.try_to::<Vector2i>();
        let segments = conversion.map_err(|_| ScriptValueError::Convert {
            expected: "Vector2i",
            found: segments_value.get_type(),
        })?;
        let minimum = Self::PLANE_VERTEX_NOISE_MIN_SEGMENTS;
        if i64::from(segments.x) >= minimum && i64::from(segments.y) >= minimum {
            return Ok(None);
        }
        let values = varray![&owner.get_name(), &segments_value.stringify()];
        let message = format_script_text(
            "Plane '%s' uses vertexOctaves with coarse segments=%s",
            &values,
        )?;
        Ok(Some(build_finding(
            FindingSeverity::Med,
            owner,
            "coarse_plane_vertex_noise",
            message,
            GString::from(
                "Increase plane segments to >= 32x32 (e.g. 48x48) for smooth vertex noise interpolation",
            ),
        )))
    }

    fn audit_oversized_textures(
        owner: &Gd<Node>,
        label: &GString,
        analysis: &MaterialAnalysis,
        findings: &mut Vec<VarDictionary>,
    ) -> Result<(), ScriptValueError> {
        for entry in &analysis.oversized_textures {
            let area = entry.width * entry.height;
            let astc_bytes = area as f64 * 1.333;
            let kilobytes = astc_bytes.div(1024.0).round() as i64;
            let values = varray![label, &entry.id, entry.width, entry.height, kilobytes];
            let message = format_script_text(
                "Material '%s' node '%s' uses %dx%d texture (~%d KB ASTC)",
                &values,
            )?;
            findings.push(build_finding(
                FindingSeverity::Med,
                owner,
                "oversized_texture",
                message,
                GString::from("Resize to <= 1024x1024 (512x512 for masks/soft textures)"),
            ));
        }
        Ok(())
    }

    fn check_linear_slot_textures(
        owner: &Gd<Node>,
        material: &Gd<Object>,
        label: &GString,
        findings: &mut Vec<VarDictionary>,
    ) -> Result<(), ScriptValueError> {
        for slot in ["link_bump", "link_opacity"] {
            let slot_id = material.read_property(slot).to_script_string()?;
            if slot_id.is_empty() {
                continue;
            }
            let slot_argument = GString::from(&slot_id).to_variant();
            let node = material.call_script_method("node_by_id", &[slot_argument])?;
            let Some(node) = node.to_object() else {
                continue;
            };
            if !node.read_property("type").compare_text("scenekit_image")? {
                continue;
            }
            let values = node
                .call_script_method("param_values", &[])?
                .to_script_dictionary()?;
            let color_space = values
                .resolve_entry("colorSpace", "srgb")
                .to_script_string()?;
            if color_space == "linear" {
                continue;
            }
            let values = varray![
                label,
                &node.read_property("id"),
                &GString::from(&color_space)
            ];
            let message = format_script_text(
                "Material '%s' mask/bump node '%s' uses colorSpace='%s'",
                &values,
            )?;
            findings.push(build_finding(
                FindingSeverity::Low,
                owner,
                "srgb_mask_texture",
                message,
                GString::from("Set colorSpace='linear' so masks share linear sampler arrays and skip sRGB decode"),
            ));
        }
        Ok(())
    }

    fn build_solid_texture_finding(
        owner: &Gd<Node>,
        label: &GString,
        node_id: &Variant,
        width: u32,
        height: u32,
    ) -> Result<VarDictionary, ScriptValueError> {
        let values = varray![label, node_id, i64::from(width), i64::from(height)];
        let message = format_script_text(
            "Material '%s' node '%s' uses a solid-color %dx%d texture",
            &values,
        )?;
        Ok(build_finding(
            FindingSeverity::Med,
            owner,
            "solid_color_texture",
            message,
            GString::from("Replace with a uniform color parameter or 4x4 texture"),
        ))
    }

    fn build_gradient_finding(
        owner: &Gd<Node>,
        label: &GString,
        node_id: &Variant,
        finding: TextureFinding,
    ) -> Result<Option<VarDictionary>, ScriptValueError> {
        let TextureFinding::Gradient1D {
            width,
            height,
            axis,
            suggested_width,
            suggested_height,
            savings_factor,
        } = finding
        else {
            return Ok(None);
        };
        let axis_name = match axis {
            GradientAxis::Vertical => "vertical",
            GradientAxis::Horizontal => "horizontal",
        };
        let values = varray![
            label,
            node_id,
            i64::from(width),
            i64::from(height),
            axis_name
        ];
        let message = format_script_text(
            "Material '%s' node '%s' uses a %dx%d 1D %s gradient texture",
            &values,
        )?;
        let hint = format_script_text(
            "Resize to %dx%d LUT (~%dx less VRAM and smaller bundle)",
            &varray![
                i64::from(suggested_width),
                i64::from(suggested_height),
                i64::from(savings_factor)
            ],
        )?;
        Ok(Some(build_finding(
            FindingSeverity::Med,
            owner,
            "gradient_1d_texture",
            message,
            hint,
        )))
    }

    fn build_low_detail_finding(
        owner: &Gd<Node>,
        label: &GString,
        node_id: &Variant,
        finding: TextureFinding,
    ) -> Result<Option<VarDictionary>, ScriptValueError> {
        let TextureFinding::LowDetailOversized {
            width,
            height,
            unique_colors,
            suggested_width,
            suggested_height,
        } = finding
        else {
            return Ok(None);
        };
        let values = varray![
            label,
            node_id,
            i64::from(width),
            i64::from(height),
            unique_colors as i64
        ];
        let message = format_script_text(
            "Material '%s' node '%s' uses a %dx%d texture with only %d flat colors",
            &values,
        )?;
        let current = u64::from(width) * u64::from(height);
        let suggested = (u64::from(suggested_width) * u64::from(suggested_height)).max(1);
        let factor = (current / suggested).max(2) as i64;
        let hint = format_script_text(
            "Downscale to %dx%d (%dx less VRAM)",
            &varray![
                i64::from(suggested_width),
                i64::from(suggested_height),
                factor
            ],
        )?;
        Ok(Some(build_finding(
            FindingSeverity::Med,
            owner,
            "flat_oversized_texture",
            message,
            hint,
        )))
    }

    fn build_opaque_alpha_finding(
        owner: &Gd<Node>,
        label: &GString,
        node_id: &Variant,
        width: u32,
        height: u32,
    ) -> Result<VarDictionary, ScriptValueError> {
        let values = varray![label, node_id, i64::from(width), i64::from(height)];
        let message = format_script_text(
            "Material '%s' node '%s' (%dx%d) has a 100%% opaque alpha channel",
            &values,
        )?;
        Ok(build_finding(
            FindingSeverity::Low,
            owner,
            "opaque_alpha_texture",
            message,
            GString::from("Export as RGB without alpha to shrink source PNG"),
        ))
    }

    fn build_texture_finding(
        owner: &Gd<Node>,
        label: &GString,
        node_id: &Variant,
        is_opacity_slot: bool,
        finding: TextureFinding,
    ) -> Result<Option<VarDictionary>, ScriptValueError> {
        match finding {
            TextureFinding::SolidColor { width, height } => Ok(Some(
                Self::build_solid_texture_finding(owner, label, node_id, width, height)?,
            )),
            TextureFinding::Gradient1D { .. } => {
                Self::build_gradient_finding(owner, label, node_id, finding)
            }
            TextureFinding::LowDetailOversized { .. } => {
                Self::build_low_detail_finding(owner, label, node_id, finding)
            }
            TextureFinding::OpaqueAlpha { width, height } if !is_opacity_slot => Ok(Some(
                Self::build_opaque_alpha_finding(owner, label, node_id, width, height)?,
            )),
            TextureFinding::OpaqueAlpha { .. } => Ok(None),
        }
    }

    fn audit_texture_findings(
        owner: &Gd<Node>,
        label: &GString,
        analysis: &MaterialAnalysis,
        findings: &mut Vec<VarDictionary>,
    ) -> Result<(), ScriptValueError> {
        for entry in &analysis.texture_findings {
            for &finding in &entry.findings {
                let built = Self::build_texture_finding(
                    owner,
                    label,
                    &entry.id,
                    entry.is_opacity_slot,
                    finding,
                )?;
                findings.extend(built);
            }
        }
        Ok(())
    }

    fn audit_material_intrinsics(
        owner: &Gd<Node>,
        material: &Gd<Object>,
        label: &GString,
        analysis: &MaterialAnalysis,
        findings: &mut Vec<VarDictionary>,
    ) -> Result<(), ScriptValueError> {
        Self::audit_oversized_textures(owner, label, analysis, findings)?;
        Self::audit_texture_findings(owner, label, analysis, findings)?;
        if analysis.requested_vtx_slots > Self::MAX_VERTEX_NOISE_SLOTS {
            let values = varray![
                label,
                analysis.requested_vtx_slots,
                Self::MAX_VERTEX_NOISE_SLOTS
            ];
            let message = format_script_text(
                "Material '%s' requests %d vertex noise slots (max %d in skVtx)",
                &values,
            )?;
            findings.push(build_finding(
                FindingSeverity::Med,
                owner,
                "vertex_noise_slots",
                message,
                GString::from("Keep total vertex noise nodes (or turbulence hoisted octaves) <= 4"),
            ));
        }
        if material.read_property("materialType").compare_text("lit")? {
            let transmission = material.read_property("transmission").to_script_float()?;
            if transmission > 0.0 && transmission < 0.1 {
                let message = format_script_text(
                    "Material '%s' has transmission=%.3f which forces full-screen refraction pass",
                    &varray![label, transmission],
                )?;
                findings.push(build_finding(
                    FindingSeverity::Med,
                    owner,
                    "tiny_transmission",
                    message,
                    GString::from("Set transmission=0.0 if refraction is not visually needed"),
                ));
            }
        }
        Self::check_linear_slot_textures(owner, material, label, findings)
    }

    fn audit_double_sided_mesh(
        owner: &Gd<Node>,
        label: &GString,
        is_double_sided: bool,
        mesh_tris: i64,
        frag_octaves: i64,
    ) -> Result<Option<VarDictionary>, ScriptValueError> {
        let is_heavy = frag_octaves >= Self::DOUBLE_SIDED_HEAVY_OCTAVES
            || mesh_tris >= Self::DOUBLE_SIDED_HEAVY_TRIS;
        if !is_double_sided || !is_heavy {
            return Ok(None);
        }
        let values = varray![label, &owner.get_name(), mesh_tris, frag_octaves];
        let message = format_script_text(
            "Material '%s' on '%s' is doubleSided (%d tris, %d frag noise octaves)",
            &values,
        )?;
        Ok(Some(build_finding(
            FindingSeverity::Med,
            owner,
            "double_sided_heavy_mesh",
            message,
            GString::from(
                "Disable doubleSided where back-faces are not visible to cut fragment cost up to 2x",
            ),
        )))
    }

    fn audit_material_on_node(
        &mut self,
        owner: &Gd<Node>,
        material: &Gd<Object>,
        is_plane: bool,
        mesh_tris: i64,
        has_no_lights_or_ibl: bool,
        analysis: &MaterialAnalysis,
    ) -> Result<Vec<VarDictionary>, ScriptValueError> {
        let mut findings = Vec::new();
        let label = resolve_material_label(owner, material)?;
        let is_double_sided = material.read_property("doubleSided").to_script_bool()?;
        let limit = if is_double_sided || is_plane {
            Self::FRAG_NOISE_DOUBLE_SIDED_MAX_OCTAVES
        } else {
            Self::FRAG_NOISE_MAX_OCTAVES
        };
        if analysis.frag_octaves >= limit {
            let noise_names = GString::from(&analysis.noise_names.join(", "));
            let values = varray![
                &label,
                &owner.get_name(),
                analysis.frag_octaves,
                &noise_names
            ];
            let message = format_script_text(
                "Material '%s' on '%s' runs %d fragment 4D FBM octaves (%s)",
                &values,
            )?;
            findings.push(build_finding(
                FindingSeverity::High,
                owner,
                "fragment_noise_octaves",
                message,
                GString::from("Set inputs/vertexOctaves on noise nodes to offload smooth FBM to vertices (up to 4 nodes in skVtx)"),
            ));
        }
        findings.extend(Self::audit_double_sided_mesh(
            owner,
            &label,
            is_double_sided,
            mesh_tris,
            analysis.frag_octaves,
        )?);
        let is_vertex_noise_plane = analysis.has_vertex_noise && is_plane;
        let is_plane_mesh = is_vertex_noise_plane && owner.is_sk_class("SKMesh");
        if is_plane_mesh && let Some(finding) = Self::audit_coarse_plane(owner)? {
            findings.push(finding);
        }
        let is_lit = material.read_property("materialType").compare_text("lit")?;
        if is_lit && has_no_lights_or_ibl {
            let message = format_script_text(
                "Material '%s' on '%s' is 'lit' in a scene with no lights or IBL",
                &varray![&label, &owner.get_name()],
            )?;
            findings.push(build_finding(
                FindingSeverity::Med,
                owner,
                "lit_without_lights",
                message,
                GString::from(
                    "Switch materialType to 'unlit' to shrink shader size and speed up GPU",
                ),
            ));
        }
        if self.reported_intrinsic.insert(material.instance_id()) {
            Self::audit_material_intrinsics(owner, material, &label, analysis, &mut findings)?;
        }
        Ok(findings)
    }

    fn audit_mesh_with_context(
        &mut self,
        mesh: &Gd<Node>,
        context: &AuditSceneContext,
        mesh_tris: i64,
    ) -> Result<Vec<VarDictionary>, ScriptValueError> {
        let is_plane = mesh.read_property("datablock").is_sk_object("SKPlane");
        let mut findings = Self::audit_mesh_geometry(mesh, mesh_tris)?;
        let lacks_lights = context.lights.is_empty() && !context.has_ibl;
        let has_no_lights_or_ibl = context.has_scene && lacks_lights;
        for material in collect_mesh_materials(mesh)? {
            let analysis = self.resolve_material_analysis(&material)?;
            let material_findings = self.audit_material_on_node(
                mesh,
                &material,
                is_plane,
                mesh_tris,
                has_no_lights_or_ibl,
                &analysis,
            )?;
            findings.extend(material_findings);
        }
        if context.has_scene {
            findings.extend(Self::audit_hidden_mesh(mesh, context, mesh_tris)?);
        }
        Ok(findings)
    }

    fn audit_cloner_motion(
        cloner: &Gd<Node>,
        stats: &ClonerStats,
        findings: &mut Vec<VarDictionary>,
    ) -> Result<(), ScriptValueError> {
        let count = stats.count;
        let is_cpu_bound = !stats.is_gpu_eligible && !stats.is_static;
        if count >= Self::GPU_MOTION_MIN_WARN_CLONES && is_cpu_bound {
            let upload_bytes = (count * 64) as f64;
            let upload_kilobytes = upload_bytes.div(1024.0).round() as i64;
            let severity = if count >= Self::CPU_CLONER_HIGH_CLONES {
                FindingSeverity::High
            } else {
                FindingSeverity::Med
            };
            let reason = GString::from(&stats.cpu_reason);
            let values = varray![&cloner.get_name(), count, upload_kilobytes, &reason];
            let message = format_script_text(
                "Cloner '%s' (%d instances, ~%d KB/frame upload) runs on CPU: %s",
                &values,
            )?;
            let hint = format_script_text(
                "Keep effectors to [Attract?] + [Curl/Random] without fields and count <= %d to enable GPU motion",
                &varray![Self::GPU_MOTION_MAX_CLONES],
            )?;
            findings.push(build_finding(
                severity,
                cloner,
                "cpu_cloner_fallback",
                message,
                hint,
            ));
        }
        if stats.total_tris > Self::CLONER_MAX_TRIS {
            let is_overtessellated = stats.has_overtessellated_micro_sphere;
            let is_dense_source = is_overtessellated || stats.avg_source_tris > 32;
            let hint = if is_dense_source {
                GString::from("Lower particle sphere segments to 4-6 or reduce instance count")
            } else {
                GString::from("Reduce instance count or simplify source mesh")
            };
            let values = varray![
                &cloner.get_name(),
                stats.total_tris,
                count,
                stats.avg_source_tris
            ];
            let message = format_script_text(
                "Cloner '%s' draws ~%d triangles (%d instances x avg %d tris)",
                &values,
            )?;
            findings.push(build_finding(
                FindingSeverity::High,
                cloner,
                "cloner_triangle_budget",
                message,
                hint,
            ));
        }
        Ok(())
    }

    fn audit_cloner_particles(
        cloner: &Gd<Node>,
        stats: &ClonerStats,
        findings: &mut Vec<VarDictionary>,
    ) -> Result<(), ScriptValueError> {
        let count = stats.count;
        if count >= Self::MICRO_PARTICLE_MIN_CLONES && stats.has_overtessellated_micro_sphere {
            let values = varray![
                &cloner.get_name(),
                Self::MICRO_PARTICLE_RADIUS,
                stats.max_micro_segments
            ];
            let message = format_script_text(
                "Cloner '%s' instances tiny spheres (radius <= %.2f) with segments=%d",
                &values,
            )?;
            findings.push(build_finding(
                FindingSeverity::High,
                cloner,
                "micro_particle_segments",
                message,
                GString::from(
                    "Reduce micro-particle sphere segments to 4-6 (GPU motion runs per-vertex)",
                ),
            ));
        }
        if count >= Self::LIT_MICRO_PARTICLE_MIN_CLONES && stats.has_lit_micro_sphere {
            let values = varray![&cloner.get_name(), count, Self::LIT_MICRO_PARTICLE_RADIUS];
            let message = format_script_text(
                "Cloner '%s' uses 'lit' shading on %d tiny particles (radius <= %.2f)",
                &values,
            )?;
            findings.push(build_finding(
                FindingSeverity::Med,
                cloner,
                "lit_micro_particles",
                message,
                GString::from("Switch micro-particle materials to 'unlit' to cut shader size 4x and skip per-vertex normal inverse"),
            ));
        }
        if count >= Self::BLEND_OVERDRAW_MIN_CLONES && stats.has_blend_material {
            let message = format_script_text(
                "Cloner '%s' draws %d alpha-blended particles (high mobile TBDR overdraw)",
                &varray![&cloner.get_name(), count],
            )?;
            findings.push(build_finding(
                FindingSeverity::Med,
                cloner,
                "transparent_particle_overdraw",
                message,
                GString::from("Keep particle radii small or use opaque/additive blending where visually equivalent"),
            ));
        }
        Ok(())
    }

    fn audit_cloner_with_stats(
        cloner: &Gd<Node>,
        stats: &ClonerStats,
    ) -> Result<Vec<VarDictionary>, ScriptValueError> {
        let mut findings = Vec::new();
        Self::audit_cloner_motion(cloner, stats, &mut findings)?;
        Self::audit_cloner_particles(cloner, stats, &mut findings)?;
        Ok(findings)
    }

    fn audit_light_findings(light: &Gd<Node>) -> Result<Vec<VarDictionary>, ScriptValueError> {
        let mut findings = Vec::new();
        let light_type = light.read_property("lightType");
        if light_type.compare_text("point")? || light_type.compare_text("spot")? {
            let range = light.read_property("range").to_script_float()?;
            if range >= Self::LARGE_LIGHT_RANGE || range <= 0.0 {
                let values = varray![&light.get_name(), &light_type, range];
                let message = format_script_text(
                    "Light '%s' (%s) has range %.1f which disables Filament froxel culling",
                    &values,
                )?;
                findings.push(build_finding(
                    FindingSeverity::Med,
                    light,
                    "infinite_light_range",
                    message,
                    GString::from("Set a finite falloff range covering only the illuminated area"),
                ));
            }
        }
        if light.read_property("castShadows").to_script_bool()? {
            let message = format_script_text(
                "Light '%s' casts shadows (adds shadow pass and shadowReceiver shader variants)",
                &varray![&light.get_name()],
            )?;
            findings.push(build_finding(
                FindingSeverity::Low,
                light,
                "shadow_casting_light",
                message,
                GString::from("Disable castShadows unless real-time shadows are visibly required"),
            ));
        }
        Ok(findings)
    }

    fn audit_lsystem_pulse(lsystem: &Gd<Node>) -> Result<Option<VarDictionary>, ScriptValueError> {
        let pulse = lsystem.read_property("pulse").to_script_dictionary()?;
        if !pulse.resolve_entry("enabled", false).to_script_bool()? {
            return Ok(None);
        }
        let capacity = pulse.resolve_entry("capacity", 128).to_script_int()?;
        if capacity <= Self::MAX_LSYSTEM_PULSE_CAPACITY {
            return Ok(None);
        }
        let message = format_script_text(
            "L-System '%s' pulse capacity is %d (loops texelFetch per trunk pixel)",
            &varray![&lsystem.get_name(), capacity],
        )?;
        let hint = format_script_text(
            "Lower pulse.capacity to <= %d if fewer pulses are simultaneously active",
            &varray![Self::MAX_LSYSTEM_PULSE_CAPACITY],
        )?;
        Ok(Some(build_finding(
            FindingSeverity::Med,
            lsystem,
            "lsystem_pulse_capacity",
            message,
            hint,
        )))
    }

    fn audit_lsystem_findings(lsystem: &Gd<Node>) -> Result<Vec<VarDictionary>, ScriptValueError> {
        let mut findings = Vec::new();
        findings.extend(Self::audit_lsystem_pulse(lsystem)?);
        let curve = lsystem.read_property("curve").to_script_dictionary()?;
        let subdivisions = curve.resolve_entry("subdivisions", 4).to_script_int()?;
        if subdivisions > Self::MAX_LSYSTEM_SUBDIVISIONS {
            let message = format_script_text(
                "L-System '%s' curve subdivisions=%d increases per-frame CPU mesh rebuild cost",
                &varray![&lsystem.get_name(), subdivisions],
            )?;
            let hint = format_script_text(
                "Keep curve.subdivisions <= %d for smooth mobile growth",
                &varray![Self::MAX_LSYSTEM_SUBDIVISIONS],
            )?;
            findings.push(build_finding(
                FindingSeverity::Med,
                lsystem,
                "lsystem_subdivisions",
                message,
                hint,
            ));
        }
        let render = lsystem.read_property("render").to_script_dictionary()?;
        let radial = render.resolve_entry("radial", 6).to_script_int()?;
        if radial > Self::MAX_LSYSTEM_RADIAL {
            let message = format_script_text(
                "L-System '%s' tube radial=%d multiplies dynamic trunk vertices",
                &varray![&lsystem.get_name(), radial],
            )?;
            let hint = format_script_text(
                "Keep render.radial <= %d on mobile",
                &varray![Self::MAX_LSYSTEM_RADIAL],
            )?;
            findings.push(build_finding(
                FindingSeverity::Med,
                lsystem,
                "lsystem_radial",
                message,
                hint,
            ));
        }
        Ok(findings)
    }

    fn audit_bloom(
        scene: &Gd<Node>,
        render: &Gd<Object>,
    ) -> Result<Option<VarDictionary>, ScriptValueError> {
        let is_bloom_on = render.read_property("bloom/enabled").to_script_bool()?;
        let bloom_resolution = render.read_property("bloom/resolution").to_script_int()?;
        let bloom_quality = render.read_property("bloom/quality").to_script_string()?;
        let is_heavy = bloom_resolution > Self::MAX_BLOOM_RESOLUTION
            || bloom_quality == "HIGH"
            || bloom_quality == "ULTRA";
        if !is_bloom_on || !is_heavy {
            return Ok(None);
        }
        let values = varray![bloom_resolution, &GString::from(&bloom_quality)];
        let message = format_script_text(
            "Bloom resolution=%d quality=%s is heavy on mobile TBDR GPUs",
            &values,
        )?;
        let hint = format_script_text(
            "Use resolution <= %d and quality LOW or MEDIUM where visuals allow",
            &varray![Self::MAX_BLOOM_RESOLUTION],
        )?;
        Ok(Some(build_finding(
            FindingSeverity::Med,
            scene,
            "heavy_bloom",
            message,
            hint,
        )))
    }

    fn audit_render_settings(
        scene: &Gd<Node>,
        render: &Gd<Object>,
    ) -> Result<Vec<VarDictionary>, ScriptValueError> {
        let bloom = Self::audit_bloom(scene, render)?;
        let toggles = [
            bloom,
            build_render_toggle(
                scene,
                render,
                "ssao/enabled",
                FindingSeverity::High,
                "mobile_ssao",
                "SSAO is enabled in SKRenderSettings (expensive full-screen pass on mobile)",
                "Disable SSAO for mobile scenes",
            )?,
            build_render_toggle(
                scene,
                render,
                "depthOfField/enabled",
                FindingSeverity::High,
                "mobile_dof",
                "Depth of Field is enabled in SKRenderSettings (expensive on mobile GPUs)",
                "Disable depthOfField for mobile scenes",
            )?,
            build_render_toggle(
                scene,
                render,
                "screenSpaceReflections/enabled",
                FindingSeverity::High,
                "mobile_ssr",
                "Screen-space reflections are enabled (heavy pass + extra shader variants)",
                "Disable screenSpaceReflections and use IBL reflections",
            )?,
            build_render_toggle(
                scene,
                render,
                "taa/enabled",
                FindingSeverity::Med,
                "mobile_taa",
                "TAA is enabled (adds motionVectors shader variants and history pass)",
                "Prefer FXAA on mobile",
            )?,
            build_render_toggle(
                scene,
                render,
                "msaa/enabled",
                FindingSeverity::Med,
                "mobile_msaa",
                "MSAA is enabled (increases mobile tile memory and bandwidth)",
                "Prefer FXAA or disable MSAA on mobile",
            )?,
        ];
        Ok(toggles.into_iter().flatten().collect())
    }

    fn audit_summary_budgets(
        scene: &Gd<Node>,
        summary: &VarDictionary,
        findings: &mut Vec<VarDictionary>,
    ) -> Result<(), ScriptValueError> {
        if summary.resolve_entry("light_count", 0).to_script_int()? > Self::MAX_MOBILE_LIGHTS {
            let light_count = summary.read_entry("light_count")?.to_script_int()?;
            let message = format_script_text(
                "Scene has %d dynamic lights (recommended <= %d on mobile)",
                &varray![light_count, Self::MAX_MOBILE_LIGHTS],
            )?;
            findings.push(build_finding(
                FindingSeverity::Med,
                scene,
                "too_many_lights",
                message,
                GString::from("Bake static fill lights into IBL or reduce light count"),
            ));
        }
        let astc_estimate = summary.resolve_entry("est_astc_bytes", 0).to_script_int()?;
        if astc_estimate > Self::SCENE_MAX_ASTC_BYTES {
            let astc_bytes = summary.read_entry("est_astc_bytes")?.to_script_float()?;
            let megabytes = astc_bytes / (1024.0 * 1024.0);
            let texture_count = summary.read_entry("texture_count")?.to_script_int()?;
            let message = format_script_text(
                "Scene textures estimate ~%.1f MB ASTC 4x4 across %d images",
                &varray![megabytes, texture_count],
            )?;
            findings.push(build_finding(
                FindingSeverity::Med,
                scene,
                "texture_budget",
                message,
                GString::from("Downscale masks/diffuse textures to 512x512 where detail allows"),
            ));
        }
        let transparent_meshes = summary
            .resolve_entry("transparent_meshes", 0)
            .to_script_int()?;
        if transparent_meshes >= Self::SCENE_MAX_TRANSPARENT_MESHES {
            let severity = if transparent_meshes >= Self::SCENE_HIGH_TRANSPARENT_MESHES {
                FindingSeverity::High
            } else {
                FindingSeverity::Med
            };
            let message = format_script_text(
                "Scene draws %d separate transparent/additive meshes (high mobile TBDR overdraw)",
                &varray![transparent_meshes],
            )?;
            findings.push(build_finding(
                severity,
                scene,
                "transparent_mesh_overdraw",
                message,
                GString::from("Merge overlapping transparent layers or keep count <= 12 on mobile"),
            ));
        }
        Ok(())
    }

    fn audit_summary_triangles(
        scene: &Gd<Node>,
        summary: &VarDictionary,
        findings: &mut Vec<VarDictionary>,
    ) -> Result<(), ScriptValueError> {
        if summary.resolve_entry("static_tris", 0).to_script_int()? > Self::SCENE_MAX_STATIC_TRIS {
            let static_tris = summary.read_entry("static_tris")?.to_script_int()?;
            let message = format_script_text(
                "Scene has %d static triangles (recommended <= %d)",
                &varray![static_tris, Self::SCENE_MAX_STATIC_TRIS],
            )?;
            findings.push(build_finding(
                FindingSeverity::Med,
                scene,
                "scene_static_tris",
                message,
                GString::from("Decimate dense imported meshes or reduce procedural segments"),
            ));
        }
        if summary.resolve_entry("cloner_tris", 0).to_script_int()? > Self::SCENE_MAX_CLONER_TRIS {
            let cloner_tris = summary.read_entry("cloner_tris")?.to_script_int()?;
            let message = format_script_text(
                "Scene cloners emit %d total triangles (recommended <= %d)",
                &varray![cloner_tris, Self::SCENE_MAX_CLONER_TRIS],
            )?;
            findings.push(build_finding(
                FindingSeverity::High,
                scene,
                "scene_cloner_tris",
                message,
                GString::from("Reduce cloner instance counts or simplify particle meshes"),
            ));
        }
        Ok(())
    }

    fn audit_scene_level_findings(
        scene: &Gd<Node>,
        render: Option<&Gd<SkRenderSettings>>,
        summary: &VarDictionary,
    ) -> Result<Vec<VarDictionary>, ScriptValueError> {
        let mut findings = Vec::new();
        if let Some(render) = render {
            let render = render.clone().upcast::<Object>();
            findings.extend(Self::audit_render_settings(scene, &render)?);
        }
        if summary.is_empty() {
            return Ok(findings);
        }
        Self::audit_summary_budgets(scene, summary, &mut findings)?;
        Self::audit_summary_triangles(scene, summary, &mut findings)?;
        Ok(findings)
    }

    fn audit_scene_meshes(&mut self, context: &AuditSceneContext) -> Result<(), ScriptValueError> {
        for mesh in &context.meshes {
            let mesh_tris = estimate_mesh_tris(mesh)?;
            let is_instanced = read_instanced_source_mesh(mesh, context)?;
            if !is_instanced {
                self.summary.static_tris += mesh_tris;
            }
            let mesh_findings = self.audit_mesh_with_context(mesh, context, mesh_tris)?;
            self.append_findings(mesh_findings);
            let is_visible_standalone = !is_instanced && mesh.read_property("visible").to_script_bool()?;
            let mut has_transparent_material = false;
            for material in collect_mesh_materials(mesh)? {
                let alpha_mode = material.read_property("alphaMode");
                if alpha_mode.compare_text("blend")? || alpha_mode.compare_text("add")? {
                    has_transparent_material = true;
                }
                self.seen_materials.insert(material.instance_id());
                let analysis = self.resolve_material_analysis(&material)?;
                self.record_material_totals(&analysis);
            }
            if is_visible_standalone && has_transparent_material {
                self.summary.transparent_meshes += 1;
            }
        }
        Ok(())
    }

    fn audit_scene_materials(
        &mut self,
        scene: &AuditedScene,
        has_no_lights_or_ibl: bool,
    ) -> Result<(), ScriptValueError> {
        for material in scene.materials.iter_shared().flatten() {
            let material = material.upcast::<Object>();
            if !self.seen_materials.insert(material.instance_id()) {
                continue;
            }
            let analysis = self.resolve_material_analysis(&material)?;
            self.record_material_totals(&analysis);
            let material_findings = self.audit_material_on_node(
                &scene.node,
                &material,
                false,
                0,
                has_no_lights_or_ibl,
                &analysis,
            )?;
            self.append_findings(material_findings);
        }
        Ok(())
    }

    fn audit_scene_cloners(&mut self, context: &AuditSceneContext) -> Result<(), ScriptValueError> {
        for cloner in &context.cloners {
            let stats = compute_cloner_stats(cloner, context)?;
            self.summary.cloner_tris += stats.total_tris;
            if stats.is_gpu_eligible {
                self.summary.gpu_instances += stats.count;
            } else if !stats.is_static {
                self.summary.cpu_instances += stats.count;
            }
            let cloner_findings = Self::audit_cloner_with_stats(cloner, &stats)?;
            self.append_findings(cloner_findings);
        }
        Ok(())
    }

    fn collect_scene_audit(&mut self, scene: &AuditedScene) -> Result<(), ScriptValueError> {
        let context = collect_scene_context(scene)?;
        self.summary.light_count = context.lights.len() as i64;
        let has_no_lights_or_ibl = context.lights.is_empty() && !context.has_ibl;
        self.audit_scene_meshes(&context)?;
        self.audit_scene_materials(scene, has_no_lights_or_ibl)?;
        self.audit_scene_cloners(&context)?;
        for light in &context.lights {
            let light_findings = Self::audit_light_findings(light)?;
            self.append_findings(light_findings);
        }
        for lsystem in &context.lsystems {
            let lsystem_findings = Self::audit_lsystem_findings(lsystem)?;
            self.append_findings(lsystem_findings);
        }
        let summary = self.summary.to_dictionary();
        let render = scene.render.as_ref();
        let level_findings = Self::audit_scene_level_findings(&scene.node, render, &summary)?;
        self.append_findings(level_findings);
        Ok(())
    }

    fn into_scene_audit(self) -> VarDictionary {
        let mut findings: Array<VarDictionary> = self.findings.into_iter().collect();
        findings.sort_unstable_by(compare_findings);
        let mut audit = VarDictionary::new();
        insert_entry(&mut audit, "findings", findings);
        insert_entry(&mut audit, "summary", self.summary.to_dictionary());
        insert_entry(&mut audit, "by_node", self.by_node);
        audit
    }

    fn resolve_scene_context(
        scene: Option<&Gd<Node>>,
    ) -> Result<AuditSceneContext, ScriptValueError> {
        match scene {
            Some(scene) => collect_scene_context(&read_audited_scene(scene)),
            None => Ok(build_empty_scene_context()),
        }
    }

    fn audit_single_mesh(
        mesh: &Gd<Node>,
        scene: Option<&Gd<Node>>,
    ) -> Result<Vec<VarDictionary>, ScriptValueError> {
        let context = Self::resolve_scene_context(scene)?;
        let mesh_tris = estimate_mesh_tris(mesh)?;
        Self::new().audit_mesh_with_context(mesh, &context, mesh_tris)
    }

    fn audit_single_cloner(
        cloner: &Gd<Node>,
        scene: Option<&Gd<Node>>,
    ) -> Result<Vec<VarDictionary>, ScriptValueError> {
        let context = Self::resolve_scene_context(scene)?;
        let stats = compute_cloner_stats(cloner, &context)?;
        Self::audit_cloner_with_stats(cloner, &stats)
    }

    fn into_finding_array(
        result: Result<Vec<VarDictionary>, ScriptValueError>,
        method: &str,
    ) -> Array<VarDictionary> {
        match result {
            Ok(findings) => findings.into_iter().collect(),
            Err(error) => {
                godot_error!("SKPerfAudit.{method}: {error}");
                Array::new()
            }
        }
    }

    const GPU_MOTION_MAX_CLONES: i64 = 20000;
    const GPU_MOTION_MIN_WARN_CLONES: i64 = 500;
    const CPU_CLONER_HIGH_CLONES: i64 = 2000;
    const CLONER_MAX_TRIS: i64 = 250_000;
    const SCENE_MAX_CLONER_TRIS: i64 = 400_000;
    const SCENE_MAX_STATIC_TRIS: i64 = 20000;
    const MESH_MAX_TRIS: i64 = 5000;
    const UNDEFORMED_SPHERE_MAX_SEGMENTS: i64 = 80;
    const EXTREME_SPHERE_MAX_SEGMENTS: i64 = 160;
    const DEFORMED_SPHERE_INFO_SEGMENTS: i64 = 120;
    const DOUBLE_SIDED_HEAVY_OCTAVES: i64 = 2;
    const DOUBLE_SIDED_HEAVY_TRIS: i64 = 10_000;
    const SCENE_MAX_TRANSPARENT_MESHES: i64 = 16;
    const SCENE_HIGH_TRANSPARENT_MESHES: i64 = 32;
    const MICRO_PARTICLE_RADIUS: f64 = 0.05;
    const MICRO_PARTICLE_MIN_CLONES: i64 = 200;
    const LIT_MICRO_PARTICLE_RADIUS: f64 = 0.04;
    const LIT_MICRO_PARTICLE_MIN_CLONES: i64 = 1000;
    const BLEND_OVERDRAW_MIN_CLONES: i64 = 2000;
    const FRAG_NOISE_MAX_OCTAVES: i64 = 6;
    const FRAG_NOISE_DOUBLE_SIDED_MAX_OCTAVES: i64 = 4;
    const MAX_VERTEX_NOISE_SLOTS: i64 = 4;
    const PLANE_VERTEX_NOISE_MIN_SEGMENTS: i64 = 24;
    const MAX_MOBILE_LIGHTS: i64 = 3;
    const LARGE_LIGHT_RANGE: f64 = 1000.0;
    const MAX_BLOOM_RESOLUTION: i64 = 256;
    const SCENE_MAX_ASTC_BYTES: i64 = 3 * 1024 * 1024;
    const MAX_LSYSTEM_PULSE_CAPACITY: i64 = 64;
    const MAX_LSYSTEM_SUBDIVISIONS: i64 = 6;
    const MAX_LSYSTEM_RADIAL: i64 = 10;
}

#[godot_api]
impl SkPerfAudit {
    pub fn audit(scene: &AuditedScene) -> VarDictionary {
        let mut audit = Self::new();
        if let Err(error) = audit.collect_scene_audit(scene) {
            godot_error!("SKPerfAudit.audit_scene: {error}");
            return VarDictionary::new();
        }
        audit.into_scene_audit()
    }


    #[func]
    fn audit_scene(scene: Option<Gd<Node>>) -> VarDictionary {
        let Some(scene) = scene else {
            return Self::new().into_scene_audit();
        };
        Self::audit(&read_audited_scene(&scene))
    }

    #[func]
    fn audit_scene_level(scene: Option<Gd<Node>>, summary: AnyDictionary) -> Array<VarDictionary> {
        let Some(scene) = scene else {
            return Array::new();
        };
        let summary = summary.into_var_dictionary();
        let render = read_audited_scene(&scene).render;
        let result = Self::audit_scene_level_findings(&scene, render.as_ref(), &summary);
        Self::into_finding_array(result, "audit_scene_level")
    }

    #[func]
    pub(crate) fn audit_mesh(
        mesh: Option<Gd<Node>>,
        scene: Option<Gd<Node>>,
    ) -> Array<VarDictionary> {
        let Some(mesh) = mesh else {
            return Array::new();
        };
        let result = Self::audit_single_mesh(&mesh, scene.as_ref());
        Self::into_finding_array(result, "audit_mesh")
    }

    #[func]
    pub(crate) fn audit_cloner(
        cloner: Option<Gd<Node>>,
        scene: Option<Gd<Node>>,
    ) -> Array<VarDictionary> {
        let Some(cloner) = cloner else {
            return Array::new();
        };
        let result = Self::audit_single_cloner(&cloner, scene.as_ref());
        Self::into_finding_array(result, "audit_cloner")
    }

    #[func]
    pub(crate) fn audit_light(light: Option<Gd<Node>>) -> Array<VarDictionary> {
        let Some(light) = light else {
            return Array::new();
        };
        Self::into_finding_array(Self::audit_light_findings(&light), "audit_light")
    }

    #[func]
    pub(crate) fn audit_lsystem(lsystem: Option<Gd<Node>>) -> Array<VarDictionary> {
        let Some(lsystem) = lsystem else {
            return Array::new();
        };
        Self::into_finding_array(Self::audit_lsystem_findings(&lsystem), "audit_lsystem")
    }

    #[func]
    pub fn format_node_warnings(findings: AnyArray) -> PackedStringArray {
        let mut warnings = PackedStringArray::new();
        for entry in findings.into_var_array().iter_shared() {
            if entry.get_type() != VariantType::DICTIONARY {
                continue;
            }
            let text = entry
                .to_script_dictionary()
                .and_then(|dictionary| format_warning_text(&dictionary));
            match text {
                Ok(text) => warnings.push(&text),
                Err(error) => {
                    godot_error!("SKPerfAudit.format_warning: {error}");
                    warnings.push(&GString::new());
                }
            }
        }
        warnings
    }

    #[func]
    pub fn format_warning(entry: AnyDictionary) -> GString {
        let entry = entry.into_var_dictionary();
        format_warning_text(&entry).unwrap_or_else(|error| {
            godot_error!("SKPerfAudit.format_warning: {error}");
            GString::new()
        })
    }

    #[func]
    pub fn format_summary(summary: AnyDictionary) -> GString {
        let summary = summary.into_var_dictionary();
        format_summary_text(&summary).unwrap_or_else(|error| {
            godot_error!("SKPerfAudit.format_summary: {error}");
            GString::new()
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct AuditSummary {
    pub(crate) static_tris: i64,
    pub(crate) cloner_tris: i64,
    pub(crate) gpu_instances: i64,
    pub(crate) cpu_instances: i64,
    pub(crate) max_frag_octaves: i64,
    pub(crate) light_count: i64,
    pub(crate) texture_count: i64,
    pub(crate) est_astc_bytes: i64,
    pub(crate) transparent_meshes: i64,
}
