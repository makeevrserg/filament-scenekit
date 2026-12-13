use crate::field::model::{FieldLayer, FieldStack};
use crate::field::util::find_field_value;
use crate::manifest::model::{Blend, Effector};
use crate::math::model::Vec3;
use crate::math::util::lerp;
use crate::noise::api::Noise;
use crate::scene::model::Context;

fn blend_layer_weight(weight: f32, sample: f32, opacity: f32, blend: Blend) -> f32 {
    match blend {
        Blend::Normal | Blend::Unsupported => lerp(weight, sample, opacity),
        Blend::Add => weight + sample * opacity,
        Blend::Subtract => weight - sample * opacity,
        Blend::Multiply => lerp(weight, weight * sample, opacity),
        Blend::Max => lerp(weight, weight.max(sample), opacity),
        Blend::Min => lerp(weight, weight.min(sample), opacity),
    }
}

pub(crate) fn build_field_stack<'a>(ctx: &Context<'a>, effector: &'a Effector) -> FieldStack<'a> {
    let layers = effector
        .fields
        .iter()
        .filter(|field_ref| field_ref.enabled)
        .filter_map(|field_ref| {
            let node = ctx.find_node_index(&field_ref.node)?;
            let field = ctx.find_field(ctx.manifest.nodes[node].field.as_deref()?)?;
            Some(FieldLayer {
                field,
                to_field: ctx.worlds[node].invert_affine(),
                opacity: field_ref.opacity,
                blend: field_ref.blend,
                value: field_ref.value,
            })
        })
        .collect();
    FieldStack {
        layers,
        clamp: effector.clamp_fields,
    }
}

impl<'a> FieldStack<'a> {
    pub(crate) fn compute_weight(
        &self,
        noise: &impl Noise,
        time: f64,
        world: Vec3,
        index: usize,
    ) -> f32 {
        if self.layers.is_empty() {
            return 1.0;
        }
        let combined = self
            .layers
            .iter()
            .filter(|layer| layer.value)
            .fold(0.0, |weight, layer| {
                let local = layer.to_field.transform_point(world);
                let Some(sample) = find_field_value(layer.field, noise, time, local, index) else {
                    return weight;
                };
                blend_layer_weight(weight, sample, layer.opacity, layer.blend)
            });
        if self.clamp {
            combined.clamp(0.0, 1.0)
        } else {
            combined
        }
    }
}
