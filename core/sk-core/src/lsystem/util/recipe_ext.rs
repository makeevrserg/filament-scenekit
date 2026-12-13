use crate::lsystem::model::{Pen, Pulse, Recipe, Values};
use crate::value::model::Value;

fn apply_values_property(values: &mut Values, key: &str, number: f64) {
    match key {
        "angle" => values.angle = number,
        "move" => values.step = number,
        "scale" => values.scale = number,
        "tropism" => values.tropism = number,
        "randomness" => values.randomness = number,
        "moveMultiplier" => values.move_multiplier = number,
        "angleMultiplier" => values.angle_multiplier = number,
        "scaleMultiplier" => values.scale_multiplier = number,
        _ => {}
    }
}

fn apply_pen_property(pen: &mut Pen, rest: &[&str], number: f64) {
    match rest {
        ["width"] => pen.width = number,
        ["section", "fold"] => pen.section.fold = number,
        ["section", "ruffle", "amplitude"] => pen.section.ruffle.amplitude = number,
        ["section", "ruffle", "waves"] => pen.section.ruffle.waves = number,
        ["section", "ruffle", "phase"] => pen.section.ruffle.phase = number,
        _ => {}
    }
}

fn apply_pulse_property(pulse: &mut Pulse, rest: &[&str], value: &Value, number: f64) {
    match rest {
        ["enabled"] => pulse.enabled = value.is_truthy(),
        ["emit"] => pulse.emit = value.is_truthy(),
        ["rate"] => pulse.rate = number,
        ["rateJitter"] => pulse.rate_jitter = number,
        ["speed"] => pulse.speed = number,
        ["speedJitter"] => pulse.speed_jitter = number,
        ["length"] => pulse.length = number,
        ["tail"] => pulse.tail = number,
        ["spread"] => pulse.spread = number,
        ["intensity"] => pulse.intensity = number,
        ["color", channel_text] => {
            if let Some(channel) = channel_text
                .parse::<usize>()
                .ok()
                .and_then(|index| pulse.color.get_mut(index))
            {
                *channel = number;
            }
        }
        _ => {}
    }
}

impl Recipe {
    pub(crate) fn apply_property(&mut self, path: &str, value: &Value) {
        let number = value.to_number();
        let parts: Vec<&str> = path.split('/').collect();
        match parts.as_slice() {
            ["growth"] => self.growth = number,
            ["values", key] => apply_values_property(&mut self.values, key, number),
            ["params", name] => {
                self.params.insert((*name).to_string(), number);
            }
            ["pens", pen_name, rest @ ..] => {
                if let Some(pen) = self.pens.get_mut(*pen_name) {
                    apply_pen_property(pen, rest, number);
                }
            }
            ["render", key] => match *key {
                "start" => self.render.start = number,
                "end" => self.render.end = number,
                "offset" => self.render.offset = number,
                _ => {}
            },
            ["pulse", rest @ ..] => {
                if let Some(pulse) = self.pulse.as_mut() {
                    apply_pulse_property(pulse, rest, value, number);
                }
            }
            _ => {}
        }
    }
}
