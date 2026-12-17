#![expect(
    clippy::disallowed_types,
    reason = "godot_api macro expansion emits sibling items referencing std::sync::Mutex"
)]

use crate::model::{MaterialSlotExpressions, ScriptValueError, ShaderNodeContext};
use crate::util::{
    AnyArrayExt, AnyDictionaryExt, VarDictionaryExt, VariantExt, format_float_literal,
    format_identifier, format_vec3_literal, format_vec4_literal, insert_entry,
};
use godot::builtin::{
    AnyArray, AnyDictionary, Array, GString, PackedFloat32Array, StringName, VarArray,
    VarDictionary, Variant, VariantType, Vector3, Vector4, varray,
};
use godot::classes::{Shader, ShaderMaterial};
use godot::global::godot_error;
use godot::meta::ToGodot;
use godot::obj::{Gd, NewGd};
use godot::register::{GodotClass, godot_api};
use std::cmp::Ordering;
use std::collections::HashMap;

#[derive(GodotClass)]
#[class(tool, init, base = RefCounted, rename = SKMatShader)]
struct SkMatShader {
    material: VarDictionary,
    uniforms: VarDictionary,
    declared: Vec<UniformDeclaration>,
    body: Vec<String>,
    variables: HashMap<String, String>,
    textures: Vec<TextureBinding>,
}

impl SkMatShader {
    fn new(material: VarDictionary) -> Self {
        Self {
            material,
            uniforms: VarDictionary::new(),
            declared: Vec::new(),
            body: Vec::new(),
            variables: HashMap::new(),
            textures: Vec::new(),
        }
    }

    fn is_declared(&self, name: &str) -> bool {
        self.declared
            .iter()
            .any(|declaration| declaration.name == name)
    }

    fn declare_uniform(&mut self, name: &str, uniform_type: &str, default: &str, property: &str) {
        if self.is_declared(name) {
            return;
        }
        self.declared.push(UniformDeclaration {
            name: name.to_owned(),
            line: format!("uniform {uniform_type} {name} = {default};"),
        });
        let mut info = VarDictionary::new();
        insert_entry(&mut info, "name", GString::from(name));
        insert_entry(&mut info, "type", GString::from(uniform_type));
        insert_entry(&mut self.uniforms, property, info);
    }

    fn read_nodes(&self) -> Result<VarDictionary, ScriptValueError> {
        self.material
            .resolve_entry("nodes", VarDictionary::new())
            .to_script_dictionary()
    }

    fn declare_number(
        &mut self,
        context: &ShaderNodeContext,
        key: &str,
        default: f64,
    ) -> Result<String, ScriptValueError> {
        let name = format!("u_{}_{key}", format_identifier(&context.id));
        let raw = context.inputs.resolve_entry(key, default);
        let raw_type = raw.get_type();
        let is_number = raw_type == VariantType::FLOAT
            || raw_type == VariantType::INT
            || raw_type == VariantType::BOOL;
        let value = if is_number {
            raw.to_script_float()?
        } else {
            default
        };
        let property = format!("nodes/{}/inputs/{key}", context.id);
        self.declare_uniform(&name, "float", &format_float_literal(value), &property);
        Ok(name)
    }

    fn declare_vec3(
        &mut self,
        context: &ShaderNodeContext,
        key: &str,
        default: VarArray,
    ) -> Result<String, ScriptValueError> {
        let name = format!("u_{}_{key}", format_identifier(&context.id));
        let input = context
            .inputs
            .resolve_entry(key, default.clone())
            .to_script_array()?;
        let value = if input.len() < 3 { default } else { input };
        let property = format!("nodes/{}/inputs/{key}", context.id);
        self.declare_uniform(&name, "vec3", &format_vec3_literal(&value)?, &property);
        Ok(name)
    }

    fn resolve_node_link(
        &mut self,
        context: &ShaderNodeContext,
        key: &str,
    ) -> Result<Option<String>, ScriptValueError> {
        let Some(target) = context.links.get(&GString::from(key).to_variant()) else {
            return Ok(None);
        };
        let id = match target.to_script_string() {
            Ok(id) => id,
            Err(error) => {
                godot_error!("SKMatShader node {} link {key}: {error}", context.id);
                return Ok(None);
            }
        };
        self.resolve_node(&id).map(Some)
    }

    fn resolve_uv(&mut self, context: &ShaderNodeContext) -> Result<String, ScriptValueError> {
        if self.resolve_node_link(context, "transform")?.is_none() {
            return Ok("uv0".to_owned());
        }
        let nodes = self.read_nodes()?;
        let transform_id = context.links.read_entry("transform")?.to_script_string()?;
        let source = nodes
            .resolve_entry(&transform_id, VarDictionary::new())
            .to_script_dictionary()?;
        let transform_context = ShaderNodeContext {
            id: transform_id,
            variable: String::new(),
            inputs: source
                .resolve_entry("inputs", VarDictionary::new())
                .to_script_dictionary()?,
            links: VarDictionary::new(),
        };
        let scale = self.declare_vec3(&transform_context, "scale", varray![1, 1, 1])?;
        let rotation = self.declare_vec3(&transform_context, "rotation", varray![0, 0, 0])?;
        let translation = self.declare_vec3(&transform_context, "translation", varray![0, 0, 0])?;
        Ok(format!("sk_xf2(uv0, {scale}, {rotation}, {translation})"))
    }

    fn emit_color(&mut self, context: &ShaderNodeContext) -> Result<(), ScriptValueError> {
        let color = self.declare_vec3(context, "color", varray![1, 1, 1])?;
        let variable = &context.variable;
        self.body
            .push(format!("vec4 {variable} = vec4({color}, 1.0);"));
        Ok(())
    }

    fn emit_image(&mut self, context: &ShaderNodeContext) -> Result<(), ScriptValueError> {
        let sampler = format!("tex_{}", format_identifier(&context.id));
        let texture = context.inputs.resolve_dictionary_entry("texture")?;
        let color_space = context.inputs.resolve_entry("colorSpace", "srgb");
        let hints = if color_space.compare_text("srgb")? {
            "source_color, filter_linear_mipmap, repeat_enable"
        } else {
            "filter_linear_mipmap, repeat_enable"
        };
        if !self.is_declared(&sampler) {
            self.declared.push(UniformDeclaration {
                name: sampler.clone(),
                line: format!("uniform sampler2D {sampler} : {hints};"),
            });
            let image_index = texture.resolve_entry("texture", -1).to_script_int()?;
            self.textures.push(TextureBinding {
                sampler: sampler.clone(),
                image_index,
            });
        }
        let power = self.declare_number(context, "power", 1.0)?;
        let invert = self.declare_number(context, "invert", 0.0)?;
        let uv = self.resolve_uv(context)?;
        let variable = &context.variable;
        self.body.extend([
            format!("vec4 {variable} = texture({sampler}, {uv});"),
            format!(
                "{variable}.rgb = mix({variable}.rgb, vec3(1.0) - {variable}.rgb, clamp({invert}, 0.0, 1.0)) * {power};"
            ),
        ]);
        Ok(())
    }

    fn emit_gradient_generator(
        &mut self,
        context: &ShaderNodeContext,
    ) -> Result<(), ScriptValueError> {
        let gradient_type = context.inputs.resolve_entry("gradientType", "linear");
        let kind = match gradient_type.to_script_string()?.as_str() {
            "radial" => 1,
            "polygonal" => 2,
            _ => 0,
        };
        let repetition_mode = context.inputs.resolve_entry("repetitionMode", "clamp");
        let is_mirror = repetition_mode.to_script_string()? == "mirror";
        let repetition = self.declare_number(context, "repetition", 1.0)?;
        let gamma = self.declare_number(context, "gamma", 1.0)?;
        let invert = self.declare_number(context, "invert", 0.0)?;
        let sides = self.declare_number(context, "polygonSides", 5.0)?;
        let uv = self.resolve_uv(context)?;
        let raw = format!("sk_gen({uv}, {kind}, {sides}) * {repetition}");
        let shaped = if is_mirror {
            format!("1.0 - abs(mod({raw}, 2.0) - 1.0)")
        } else {
            format!("clamp({raw}, 0.0, 1.0)")
        };
        let variable = &context.variable;
        self.body.extend([
            format!("float g_{variable} = {shaped};"),
            format!("g_{variable} = pow(max(g_{variable}, 0.0), max({gamma}, 0.01));"),
            format!(
                "g_{variable} = mix(g_{variable}, 1.0 - g_{variable}, clamp({invert}, 0.0, 1.0));"
            ),
            format!("vec4 {variable} = vec4(vec3(g_{variable}), 1.0);"),
        ]);
        Ok(())
    }

    fn sort_gradient_stops(stops: &VarArray) -> Result<Vec<VarDictionary>, ScriptValueError> {
        let dictionaries = stops
            .iter_shared()
            .map(|stop| stop.to_script_dictionary())
            .collect::<Result<Vec<VarDictionary>, ScriptValueError>>()?;
        if dictionaries.len() < 2 {
            return Ok(dictionaries);
        }
        let positions = dictionaries
            .iter()
            .map(|stop| stop.read_entry("position")?.to_script_float())
            .collect::<Result<Vec<f64>, ScriptValueError>>()?;
        let mut order: Array<i64> = (0..positions.len()).map(|index| index as i64).collect();
        order.sort_unstable_by(|left, right| {
            let left_position = positions[*left as usize];
            let right_position = positions[*right as usize];
            left_position
                .partial_cmp(&right_position)
                .unwrap_or(Ordering::Equal)
        });
        Ok(order
            .iter_shared()
            .map(|index| dictionaries[index as usize].clone())
            .collect())
    }

    fn build_gradient_color(
        sorted: &[VarDictionary],
        position_variable: &str,
        is_smooth: bool,
    ) -> Result<String, ScriptValueError> {
        let Some(first) = sorted.first() else {
            return Ok(format!("vec3({position_variable})"));
        };
        let first_color = first.read_entry("color")?.to_script_array()?;
        sorted
            .windows(2)
            .try_fold(format_vec3_literal(&first_color)?, |color_expr, pair| {
                let current_color = pair[1].read_entry("color")?.to_script_array()?;
                let previous_position = pair[0].read_entry("position")?.to_script_float()?;
                let current_position = pair[1].read_entry("position")?.to_script_float()?;
                let previous = format_float_literal(previous_position);
                let current = format_float_literal(current_position);
                let factor = format!(
                    "clamp(({position_variable} - {previous}) / max({current} - {previous}, 1e-6), 0.0, 1.0)"
                );
                let factor = if is_smooth {
                    format!("smoothstep(0.0, 1.0, {factor})")
                } else {
                    factor
                };
                let color = format_vec3_literal(&current_color)?;
                Ok(format!("mix({color_expr}, {color}, {factor})"))
            })
    }

    fn emit_gradient(&mut self, context: &ShaderNodeContext) -> Result<(), ScriptValueError> {
        let source = self.resolve_node_link(context, "texture")?;
        let gradient = context.inputs.resolve_dictionary_entry("gradient")?;
        let stops = gradient
            .resolve_entry("stops", VarArray::new())
            .to_script_array()?;
        let interpolation = gradient.resolve_entry("interpolation", "linear");
        let is_smooth = interpolation.to_script_string()? == "smooth";
        let sorted = Self::sort_gradient_stops(&stops)?;
        let variable = &context.variable;
        let position_variable = format!("t_{variable}");
        let luma = source.map_or_else(
            || "0.0".to_owned(),
            |source| format!("sk_luma({source}.rgb)"),
        );
        self.body
            .push(format!("float {position_variable} = {luma};"));
        let color = Self::build_gradient_color(&sorted, &position_variable, is_smooth)?;
        self.body
            .push(format!("vec4 {variable} = vec4({color}, 1.0);"));
        Ok(())
    }

    fn emit_mix(&mut self, context: &ShaderNodeContext) -> Result<(), ScriptValueError> {
        let background = self.resolve_node_link(context, "bg")?;
        let foreground = self.resolve_node_link(context, "fg")?;
        let amount_link = self.resolve_node_link(context, "mix")?;
        let background_expr = match background {
            Some(background) => background,
            None => format!(
                "vec4({}, 1.0)",
                self.declare_vec3(context, "bg", varray![0, 0, 0])?
            ),
        };
        let foreground_expr = match foreground {
            Some(foreground) => foreground,
            None => format!(
                "vec4({}, 1.0)",
                self.declare_vec3(context, "fg", varray![1, 1, 1])?
            ),
        };
        let amount = match amount_link {
            Some(amount_link) => format!("sk_luma({amount_link}.rgb)"),
            None => self.declare_number(context, "mix", 1.0)?,
        };
        let blend = context.inputs.resolve_entry("blend", "mix");
        let blended = if blend.to_script_string()? == "multiply" {
            format!("{background_expr} * {foreground_expr}")
        } else {
            foreground_expr
        };
        let variable = &context.variable;
        self.body.push(format!(
            "vec4 {variable} = mix({background_expr}, {blended}, clamp({amount}, 0.0, 1.0));"
        ));
        Ok(())
    }

    fn emit_range(&mut self, context: &ShaderNodeContext) -> Result<(), ScriptValueError> {
        let source = self.resolve_node_link(context, "input")?;
        let input = source.map_or_else(|| "vec3(0.5)".to_owned(), |source| format!("{source}.rgb"));
        let input_min = self.declare_number(context, "inputMin", 0.0)?;
        let input_max = self.declare_number(context, "inputMax", 1.0)?;
        let output_min = self.declare_number(context, "outputMin", 0.0)?;
        let output_max = self.declare_number(context, "outputMax", 1.0)?;
        let span = format!(
            "max(abs({input_max} - {input_min}), 1e-6) * sign({input_max} - {input_min} + 1e-9)"
        );
        let factor = format!("(({input} - vec3({input_min})) / ({span}))");
        let interpolation = context.inputs.resolve_entry("interpolation", "linear");
        let shaped = if interpolation.to_script_string()? == "smoothstep" {
            format!("smoothstep(vec3(0.0), vec3(1.0), {factor})")
        } else if context.inputs.resolve_entry("clamp", false).booleanize() {
            format!("clamp({factor}, vec3(0.0), vec3(1.0))")
        } else {
            factor
        };
        let variable = &context.variable;
        self.body.push(format!(
            "vec4 {variable} = vec4(mix(vec3({output_min}), vec3({output_max}), {shaped}), 1.0);"
        ));
        Ok(())
    }

    fn emit_color_correction(
        &mut self,
        context: &ShaderNodeContext,
    ) -> Result<(), ScriptValueError> {
        let source = self.resolve_node_link(context, "input")?;
        let input = source.map_or_else(|| "vec3(1.0)".to_owned(), |source| format!("{source}.rgb"));
        let brightness = self.declare_number(context, "brightness", 1.0)?;
        let contrast = self.declare_number(context, "contrast", 0.0)?;
        let gamma = self.declare_number(context, "gamma", 1.0)?;
        let gain = self.declare_number(context, "gain", 1.0)?;
        let exposure = self.declare_number(context, "exposure", 0.0)?;
        let saturation = self.declare_number(context, "saturation", 1.0)?;
        let invert = self.declare_number(context, "invert", 0.0)?;
        let mask = self.declare_number(context, "mask", 1.0)?;
        let variable = &context.variable;
        let corrected = format!("cc_{variable}");
        self.body.extend([
            format!("vec3 {corrected} = {input} * {brightness};"),
            format!("{corrected} = mix({corrected}, vec3(1.0) - {corrected}, clamp({invert}, 0.0, 1.0));"),
            format!("float {corrected}_max = max({corrected}.r, max({corrected}.g, {corrected}.b));"),
            format!("{corrected} = mix(vec3({corrected}_max), {corrected}, max({saturation}, 0.0));"),
            format!(
                "{corrected} = (pow(max({corrected}, vec3(0.0)), vec3(1.0 / max({gamma}, 0.01))) - vec3(0.5)) * (1.0 + {contrast}) + vec3(0.5);"
            ),
            format!("{corrected} *= {gain} * exp2({exposure});"),
            format!(
                "vec4 {variable} = vec4(mix({input}, {corrected}, clamp({mask}, 0.0, 1.0)), 1.0);"
            ),
        ]);
        Ok(())
    }

    fn emit_noise(&mut self, context: &ShaderNodeContext) -> Result<(), ScriptValueError> {
        let octaves = self.declare_number(context, "octaves", 1.0)?;
        let omega = self.declare_number(context, "omega", 0.5)?;
        let lacunarity = self.declare_number(context, "lacunarity", 2.0)?;
        let gamma = self.declare_number(context, "gamma", 1.0)?;
        let contrast = self.declare_number(context, "contrast", 0.0)?;
        let invert = self.declare_number(context, "invert", 0.0)?;
        let power = self.declare_number(context, "power", 1.0)?;
        let phase = self.declare_number(context, "phase", 0.0)?;
        let variable = &context.variable;
        let noise = format!("nz_{variable}");
        self.body.extend([
            format!(
                "float {noise} = sk_fbm(v_obj + vec3(0.0, 0.0, {phase}), {octaves}, {omega}, {lacunarity});"
            ),
            format!(
                "{noise} = (pow(clamp({noise}, 0.0, 1.0), max({gamma}, 0.01)) - 0.5) * (1.0 + {contrast}) + 0.5;"
            ),
            format!(
                "vec4 {variable} = vec4(vec3(mix({noise}, 1.0 - {noise}, clamp({invert}, 0.0, 1.0)) * {power}), 1.0);"
            ),
        ]);
        Ok(())
    }

    fn resolve_node(&mut self, id: &str) -> Result<String, ScriptValueError> {
        if let Some(variable) = self.variables.get(id) {
            return Ok(variable.clone());
        }
        let nodes = self.read_nodes()?;
        let variable = format!("n_{}", format_identifier(id));
        self.variables.insert(id.to_owned(), variable.clone());
        let Some(node) = nodes.get(&GString::from(id).to_variant()) else {
            self.body.push(format!("vec4 {variable} = vec4(1.0);"));
            return Ok(variable);
        };
        let node = node.to_script_dictionary()?;
        let context = ShaderNodeContext {
            id: id.to_owned(),
            variable,
            inputs: node
                .resolve_entry("inputs", VarDictionary::new())
                .to_script_dictionary()?,
            links: node
                .resolve_entry("links", VarDictionary::new())
                .to_script_dictionary()?,
        };
        let node_type = node
            .resolve_entry("type", GString::new())
            .to_script_string()?;
        match node_type.as_str() {
            "scenekit_color" => self.emit_color(&context)?,
            "scenekit_image" => self.emit_image(&context)?,
            "scenekit_gradient_generator" => self.emit_gradient_generator(&context)?,
            "scenekit_gradient" => self.emit_gradient(&context)?,
            "mix" => self.emit_mix(&context)?,
            "scenekit_range" => self.emit_range(&context)?,
            "scenekit_color_correction" => self.emit_color_correction(&context)?,
            "scenekit_noise" => self.emit_noise(&context)?,
            _ => self
                .body
                .push(format!("vec4 {} = vec4(1.0);", context.variable)),
        }
        Ok(context.variable)
    }

    fn resolve_link(
        &mut self,
        links: &VarDictionary,
        key: &str,
    ) -> Result<Option<String>, ScriptValueError> {
        let Some(target) = links.get(&GString::from(key).to_variant()) else {
            return Ok(None);
        };
        self.resolve_node(&target.to_script_string()?).map(Some)
    }

    fn declare_material_uniforms(&mut self, has_bump: bool) -> Result<(), ScriptValueError> {
        let material = self.material.clone();
        if has_bump {
            let height = material
                .resolve_entry("bumpHeight", 0.0)
                .to_script_float()?;
            self.declare_uniform(
                "u_bump_height",
                "float",
                &format_float_literal(height),
                "bumpHeight",
            );
        }
        let base_color = material
            .resolve_entry("baseColor", varray![1, 1, 1, 1])
            .to_script_array()?;
        let emissive = material
            .resolve_entry("emissive", varray![0, 0, 0])
            .to_script_array()?;
        let base_literal = format_vec4_literal(&base_color)?;
        self.declare_uniform("u_base", "vec4", &base_literal, "baseColor");
        let emissive_literal = format_vec3_literal(&emissive)?;
        self.declare_uniform("u_emissive", "vec3", &emissive_literal, "emissive");
        let strength = material
            .resolve_entry("emissiveStrength", 1.0)
            .to_script_float()?;
        let strength_literal = format_float_literal(strength);
        self.declare_uniform("u_strength", "float", &strength_literal, "emissiveStrength");
        Ok(())
    }

    fn build_header(&self, is_lit: bool, blend: &str) -> Vec<String> {
        let lighting_modes: &[&str] = if is_lit { &[] } else { &["unshaded"] };
        let blend_modes: &[&str] = match blend {
            "add" => &["blend_add", "depth_draw_never"],
            "blend" => &["blend_mix"],
            _ => &[],
        };
        let modes: Vec<&str> = ["cull_disabled"]
            .iter()
            .chain(lighting_modes)
            .chain(blend_modes)
            .copied()
            .collect();
        let varyings: &[&str] = if is_lit {
            &["varying vec3 v_obj;", "varying vec3 v_view_normal;"]
        } else {
            &["varying vec3 v_obj;"]
        };
        let vertex = if is_lit {
            "void vertex() {\n\tv_obj = VERTEX;\n\tv_view_normal = MODELVIEW_NORMAL_MATRIX * NORMAL;\n}"
        } else {
            "void vertex() {\n\tv_obj = VERTEX;\n}"
        };
        let declarations = self
            .declared
            .iter()
            .map(|declaration| declaration.line.clone());
        [
            "shader_type spatial;".to_owned(),
            format!("render_mode {};", modes.join(", ")),
        ]
        .into_iter()
        .chain(varyings.iter().map(ToString::to_string))
        .chain(declarations)
        .chain([Self::SHADER_LIBRARY.to_owned(), vertex.to_owned()])
        .collect()
    }

    fn build_emission(
        emissive_expr: Option<&str>,
        rim: &VarDictionary,
    ) -> Result<String, ScriptValueError> {
        let scale = format_float_literal(Self::EMISSION_SCALE);
        let emission = match emissive_expr {
            Some(emissive_expr) => {
                format!("max({emissive_expr}.rgb, vec3(0.0)) * u_strength * {scale}")
            }
            None => format!("u_emissive * u_strength * {scale}"),
        };
        if rim.is_empty() {
            return Ok(emission);
        }
        let rim_color = rim
            .resolve_entry("color", varray![0, 0, 0])
            .to_script_array()?;
        let color = format_vec3_literal(&rim_color)?;
        let power = format_float_literal(rim.resolve_entry("power", 3.0).to_script_float()?);
        Ok(format!(
            "{emission} + {color} * pow(max(1.0 - dot(NORMAL, VIEW), 0.0), max({power}, 0.001))"
        ))
    }

    fn build_lighting_lines(is_lit: bool, bump_expr: Option<&str>) -> Vec<String> {
        if !is_lit {
            return Vec::new();
        }
        let normal = match bump_expr {
            Some(bump_expr) => format!(
                "\tNORMAL = sk_bump(sk_bump_luma({bump_expr}.rgb) * u_bump_height, VERTEX, sk_n);"
            ),
            None => "\tNORMAL = sk_n;".to_owned(),
        };
        vec![
            "\tfloat sk_n_len = length(v_view_normal);".to_owned(),
            "\tvec3 sk_n = (sk_n_len > 1e-6) ? (v_view_normal / sk_n_len) : NORMAL;".to_owned(),
            "\tif (dot(sk_n, VIEW) < 0.0) { sk_n = -sk_n; }".to_owned(),
            normal,
        ]
    }

    fn build_surface_lines(&self, is_lit: bool) -> Result<Vec<String>, ScriptValueError> {
        if !is_lit {
            return Ok(Vec::new());
        }
        let roughness = self
            .material
            .resolve_entry("roughness", 0.5)
            .to_script_float()?;
        let metallic = self
            .material
            .resolve_entry("metallic", 0.0)
            .to_script_float()?;
        let roughness = format_float_literal(roughness);
        let metallic = format_float_literal(metallic);
        Ok(vec![format!(
            "\tROUGHNESS = {roughness};\n\tMETALLIC = {metallic};"
        )])
    }

    fn build_fragment(
        &self,
        is_lit: bool,
        blend: &str,
        slots: &MaterialSlotExpressions,
    ) -> Result<Vec<String>, ScriptValueError> {
        let base_expr = slots.base.as_deref();
        let base_rgb = base_expr.map_or_else(
            || "u_base.rgb".to_owned(),
            |base| format!("max({base}.rgb, vec3(0.0))"),
        );
        let alpha = base_expr.map_or_else(
            || "u_base.a".to_owned(),
            |base| format!("u_base.a * {base}.a"),
        );
        let alpha = match slots.opacity.as_deref() {
            Some(opacity) => format!("({alpha}) * sk_luma({opacity}.rgb)"),
            None => alpha,
        };
        let rim = self
            .material
            .resolve_entry("rim", VarDictionary::new())
            .to_script_dictionary()?;
        let emission = Self::build_emission(slots.emissive.as_deref(), &rim)?;
        let output = if is_lit {
            "\tALBEDO = base_rgb;\n\tEMISSION = emission_rgb;"
        } else {
            "\tALBEDO = base_rgb + emission_rgb;"
        };
        let alpha_lines = if blend == "opaque" {
            Vec::new()
        } else {
            vec![format!("\tALPHA = clamp({alpha}, 0.0, 1.0);")]
        };
        let surface_lines = self.build_surface_lines(is_lit)?;
        let body = self.body.iter().map(|line| format!("\t{line}"));
        Ok([
            "void fragment() {".to_owned(),
            "\tvec2 uv0 = UV;".to_owned(),
        ]
        .into_iter()
        .chain(body)
        .chain(Self::build_lighting_lines(is_lit, slots.bump.as_deref()))
        .chain([
            format!("\tvec3 base_rgb = {base_rgb};"),
            format!("\tvec3 emission_rgb = {emission};"),
            output.to_owned(),
        ])
        .chain(alpha_lines)
        .chain(surface_lines)
        .chain(["}".to_owned()])
        .collect())
    }

    fn build_shader_material(&self, code: &str, images: &VarArray) -> Gd<ShaderMaterial> {
        let mut shader = Shader::new_gd();
        shader.set_code(code);
        let mut result = ShaderMaterial::new_gd();
        result.set_shader(&shader);
        for binding in &self.textures {
            let image = usize::try_from(binding.image_index)
                .ok()
                .and_then(|index| images.get(index));
            if let Some(image) = image {
                result.set_shader_parameter(&StringName::from(binding.sampler.as_str()), &image);
            }
        }
        result
    }

    fn generate(mut self, images: &VarArray) -> Result<VarDictionary, ScriptValueError> {
        let links = self
            .material
            .resolve_entry("links", VarDictionary::new())
            .to_script_dictionary()?;
        let material_type = self.material.resolve_entry("materialType", "lit");
        let is_lit = material_type.compare_text("lit")?;
        let slots = MaterialSlotExpressions {
            base: self.resolve_link(&links, "baseColor")?,
            emissive: self.resolve_link(&links, "emissive")?,
            opacity: self.resolve_link(&links, "opacity")?,
            bump: if is_lit {
                self.resolve_link(&links, "bump")?
            } else {
                None
            },
        };
        self.declare_material_uniforms(slots.bump.is_some())?;
        let blend = self
            .material
            .resolve_entry("alphaMode", "opaque")
            .to_script_string()?;
        let header = self.build_header(is_lit, &blend);
        let fragment = self.build_fragment(is_lit, &blend, &slots)?;
        let code = header
            .into_iter()
            .chain(fragment)
            .collect::<Vec<String>>()
            .join("\n");
        let mut result = VarDictionary::new();
        insert_entry(
            &mut result,
            "material",
            self.build_shader_material(&code, images),
        );
        insert_entry(&mut result, "uniforms", self.uniforms);
        Ok(result)
    }

    fn resolve_property_value(
        info: &VarDictionary,
        value: &Variant,
    ) -> Result<Option<Variant>, ScriptValueError> {
        let uniform_type = info.read_entry("type")?;
        if value.get_type() == VariantType::PACKED_FLOAT32_ARRAY {
            let conversion = value.try_to::<PackedFloat32Array>();
            let array = conversion.map_err(|_| ScriptValueError::Convert {
                expected: "PackedFloat32Array",
                found: value.get_type(),
            })?;
            let is_vec3 = uniform_type.compare_text("vec3")?;
            let is_vec4 = uniform_type.compare_text("vec4")?;
            let converted = match array.as_slice() {
                [x, y, z, ..] if is_vec3 => Some(Vector3::new(*x, *y, *z).to_variant()),
                [x, y, z, rest @ ..] if is_vec4 => {
                    let w = rest.first().copied().unwrap_or(1.0);
                    Some(Vector4::new(*x, *y, *z, w).to_variant())
                }
                _ => None,
            };
            return Ok(converted);
        }
        if uniform_type.compare_text("float")? {
            return Ok(Some(value.to_script_float()?.to_variant()));
        }
        let is_vector = uniform_type.compare_text("vec3")? || uniform_type.compare_text("vec4")?;
        if is_vector {
            return Ok(None);
        }
        Ok(Some(value.clone()))
    }

    fn apply_uniform(
        shader_material: &mut Gd<ShaderMaterial>,
        uniforms: &VarDictionary,
        property: &GString,
        value: &Variant,
    ) -> Result<(), ScriptValueError> {
        let Some(info) = uniforms.get(&property.to_variant()) else {
            return Ok(());
        };
        let info = info.to_script_dictionary()?;
        let Some(converted) = Self::resolve_property_value(&info, value)? else {
            return Ok(());
        };
        let name = info.read_entry("name")?;
        let conversion = name.try_to_relaxed::<StringName>();
        let parameter = conversion.map_err(|_| ScriptValueError::Convert {
            expected: "StringName",
            found: name.get_type(),
        })?;
        shader_material.set_shader_parameter(&parameter, &converted);
        Ok(())
    }

    const EMISSION_SCALE: f64 = 0.02;
    const SHADER_LIBRARY: &str = r#"
float sk_luma(vec3 c) { return clamp(dot(c, vec3(0.2126, 0.7152, 0.0722)), 0.0, 1.0); }
vec2 sk_xf2(vec2 uv, vec3 scale, vec3 rot_deg, vec3 trans) {
	vec2 p = vec2(uv.x, 1.0 - uv.y);
	float a = radians(rot_deg.z);
	float c = cos(a);
	float s = sin(a);
	vec2 q = (mat2(vec2(c, -s), vec2(s, c)) * ((p - vec2(0.5)) - trans.xy)) / (max(abs(scale.xy), vec2(1e-6)) * (step(vec2(0.0), scale.xy) * 2.0 - vec2(1.0))) + vec2(0.5);
	return vec2(q.x, 1.0 - q.y);
}
float sk_gen(vec2 uv, int kind, float sides) {
	if (kind == 1) {
		return length(uv - vec2(0.5)) * 2.0;
	}
	if (kind == 2) {
		vec2 c = uv - vec2(0.5);
		float n = max(floor(sides + 0.5), 3.0);
		float sector = 6.2831855 / n;
		float a = atan(c.y, c.x);
		return length(c) * 2.0 * cos(a - sector * floor(a / sector + 0.5));
	}
	return uv.x;
}
float sk_hash(vec3 p) {
	p = fract(p * 0.3183099 + vec3(0.1, 0.2, 0.3));
	p *= 17.0;
	return fract(p.x * p.y * p.z * (p.x + p.y + p.z));
}
float sk_vnoise(vec3 p) {
	vec3 i = floor(p);
	vec3 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(mix(sk_hash(i), sk_hash(i + vec3(1.0, 0.0, 0.0)), f.x), mix(sk_hash(i + vec3(0.0, 1.0, 0.0)), sk_hash(i + vec3(1.0, 1.0, 0.0)), f.x), f.y),
		mix(mix(sk_hash(i + vec3(0.0, 0.0, 1.0)), sk_hash(i + vec3(1.0, 0.0, 1.0)), f.x), mix(sk_hash(i + vec3(0.0, 1.0, 1.0)), sk_hash(i + vec3(1.0, 1.0, 1.0)), f.x), f.y), f.z);
}
float sk_fbm(vec3 p, float octaves, float omega, float lacunarity) {
	float acc = 0.0;
	float amp = 1.0;
	float norm = 0.0;
	for (int i = 0; i < 4; i++) {
		if (float(i) >= octaves) {
			break;
		}
		acc += amp * sk_vnoise(p);
		norm += amp;
		amp *= omega;
		p *= lacunarity;
	}
	return acc / max(norm, 1e-5);
}
float sk_bump_luma(vec3 c) { return dot(c, vec3(0.2126, 0.7152, 0.0722)); }
vec3 sk_bump(float h, vec3 P, vec3 N) {
	vec3 dpdx = dFdx(P);
	vec3 dpdy = dFdy(P);
	vec3 r1 = cross(dpdy, N);
	float det = dot(dpdx, r1);
	float dhx = dFdx(h);
	float dhy = dFdy(h);
	if (abs(det) <= 1e-10) {
		return N;
	}
	vec3 perturbed = N * abs(det) - ((r1 * dhx + cross(N, dpdx) * dhy) * sign(det));
	float plen = length(perturbed);
	return (plen > 1e-10) ? (perturbed / plen) : N;
}
"#;
}

#[godot_api]
impl SkMatShader {
    #[func]
    fn build(material: AnyDictionary, images: AnyArray) -> VarDictionary {
        let images = images.into_var_array();
        match Self::new(material.into_var_dictionary()).generate(&images) {
            Ok(result) => result,
            Err(error) => {
                godot_error!("SKMatShader.build: {error}");
                VarDictionary::new()
            }
        }
    }

    #[func]
    fn apply_property(
        mut shader_material: Gd<ShaderMaterial>,
        uniforms: AnyDictionary,
        property: GString,
        value: Variant,
    ) {
        let uniforms = uniforms.into_var_dictionary();
        let applied = Self::apply_uniform(&mut shader_material, &uniforms, &property, &value);
        if let Err(error) = applied {
            godot_error!("SKMatShader.apply_property {property}: {error}");
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct UniformDeclaration {
    name: String,
    line: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TextureBinding {
    sampler: String,
    image_index: i64,
}
