use std::collections::BTreeMap;

use serde::Deserialize;

use crate::manifest::Curve;
use crate::value::Value;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Recipe {
    pub premise: String,
    pub rules: String,
    pub context_ignore: String,
    pub growth: f64,
    pub values: Values,
    pub params: BTreeMap<String, f64>,
    pub curve: CurveSettings,
    pub render: Render,
    pub modules: BTreeMap<String, ModuleBinding>,
    pub pens: BTreeMap<String, Pen>,
    pub pulse: Option<Pulse>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Values {
    pub angle: f64,
    #[serde(rename = "move")]
    pub step: f64,
    pub scale: f64,
    pub tropism: f64,
    pub randomness: f64,
    #[serde(deserialize_with = "whole::u64")]
    pub seed: u64,
    pub move_multiplier: f64,
    pub angle_multiplier: f64,
    pub scale_multiplier: f64,
    pub grow_angle: bool,
    pub grow_scale: bool,
    pub grow_move: bool,
}

impl Default for Values {
    fn default() -> Self {
        Self {
            angle: 25.7,
            step: 0.12,
            scale: 0.02,
            tropism: 0.05,
            randomness: 0.0,
            seed: 1337,
            move_multiplier: 0.9,
            angle_multiplier: 1.0,
            scale_multiplier: 0.8,
            grow_angle: true,
            grow_scale: true,
            grow_move: true,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CurveSettings {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(deserialize_with = "whole::u32")]
    pub subdivisions: u32,
    pub tension: f64,
}

impl Default for CurveSettings {
    fn default() -> Self {
        Self { kind: "catmull_rom".into(), subdivisions: 4, tension: 0.5 }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Render {
    pub mode: String,
    #[serde(deserialize_with = "whole::u32")]
    pub radial: u32,
    pub cap_ends: bool,
    pub cap_style: String,
    pub material: Option<String>,
    pub start: f64,
    pub end: f64,
    pub offset: f64,
    pub taper: Option<Curve>,
}

impl Default for Render {
    fn default() -> Self {
        Self {
            mode: "sweep".into(),
            radial: 6,
            cap_ends: true,
            cap_style: "flat".into(),
            material: None,
            start: 0.0,
            end: 1.0,
            offset: 0.0,
            taper: None,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ModuleBinding {
    pub datablock: String,
    pub align: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Pen {
    pub section: PenSection,
    pub width: f64,
    pub taper: Option<Curve>,
    pub material: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PenSection {
    pub kind: String,
    pub fold: f64,
    #[serde(deserialize_with = "whole::u32")]
    pub columns: u32,
    pub ruffle: Ruffle,
}

impl Default for PenSection {
    fn default() -> Self {
        Self { kind: "ribbon".into(), fold: 0.0, columns: 3, ruffle: Ruffle::default() }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Ruffle {
    pub amplitude: f64,
    pub waves: f64,
    pub phase: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Pulse {
    pub enabled: bool,
    pub emit: bool,
    #[serde(deserialize_with = "whole::u32")]
    pub capacity: u32,
    pub rate: f64,
    pub rate_jitter: f64,
    pub speed: f64,
    pub speed_jitter: f64,
    pub length: f64,
    pub tail: f64,
    pub spread: f64,
    pub color: [f64; 3],
    pub intensity: f64,
    #[serde(deserialize_with = "whole::u64")]
    pub seed: u64,
}

impl Default for Pulse {
    fn default() -> Self {
        Self {
            enabled: false,
            emit: false,
            capacity: 128,
            rate: 1.0,
            rate_jitter: 0.0,
            speed: 1.0,
            speed_jitter: 0.0,
            length: 0.01,
            tail: 0.1,
            spread: 0.0,
            color: [1.0; 3],
            intensity: 1.0,
            seed: 0,
        }
    }
}

impl Recipe {
    pub(crate) fn set(&mut self, path: &str, value: &Value) {
        let number = value.number();
        let parts: Vec<&str> = path.split('/').collect();
        match parts.as_slice() {
            ["growth"] => self.growth = number,
            ["values", key] => {
                let v = &mut self.values;
                match *key {
                    "angle" => v.angle = number,
                    "move" => v.step = number,
                    "scale" => v.scale = number,
                    "tropism" => v.tropism = number,
                    "randomness" => v.randomness = number,
                    "moveMultiplier" => v.move_multiplier = number,
                    "angleMultiplier" => v.angle_multiplier = number,
                    "scaleMultiplier" => v.scale_multiplier = number,
                    _ => {}
                }
            }
            ["params", name] => {
                self.params.insert((*name).to_string(), number);
            }
            ["pens", pen, rest @ ..] => {
                let Some(pen) = self.pens.get_mut(*pen) else { return };
                match rest {
                    ["width"] => pen.width = number,
                    ["section", "fold"] => pen.section.fold = number,
                    ["section", "ruffle", "amplitude"] => pen.section.ruffle.amplitude = number,
                    ["section", "ruffle", "waves"] => pen.section.ruffle.waves = number,
                    ["section", "ruffle", "phase"] => pen.section.ruffle.phase = number,
                    _ => {}
                }
            }
            ["render", key] => match *key {
                "start" => self.render.start = number,
                "end" => self.render.end = number,
                "offset" => self.render.offset = number,
                _ => {}
            },
            ["pulse", rest @ ..] => {
                let Some(pulse) = self.pulse.as_mut() else { return };
                match rest {
                    ["enabled"] => pulse.enabled = value.truthy(),
                    ["emit"] => pulse.emit = value.truthy(),
                    ["rate"] => pulse.rate = number,
                    ["rateJitter"] => pulse.rate_jitter = number,
                    ["speed"] => pulse.speed = number,
                    ["speedJitter"] => pulse.speed_jitter = number,
                    ["length"] => pulse.length = number,
                    ["tail"] => pulse.tail = number,
                    ["spread"] => pulse.spread = number,
                    ["intensity"] => pulse.intensity = number,
                    ["color", i] => {
                        if let Some(c) = i.parse::<usize>().ok().and_then(|i| pulse.color.get_mut(i)) {
                            *c = number;
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

/// JSON numbers carry no integer type: editors (Godot dictionaries) write 5 as 5.0.
mod whole {
    use serde::{Deserialize, Deserializer, de::Error};

    fn number<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f64, D::Error> {
        let n = f64::deserialize(deserializer)?;
        if n.fract() == 0.0 && n >= 0.0 { Ok(n) } else { Err(D::Error::custom(format!("expected a whole number, got {n}"))) }
    }

    pub fn u32<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
        let n = number(deserializer)?;
        if n <= f64::from(u32::MAX) { Ok(n as u32) } else { Err(D::Error::custom(format!("{n} does not fit u32"))) }
    }

    pub fn u64<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
        Ok(number(deserializer)? as u64)
    }
}
