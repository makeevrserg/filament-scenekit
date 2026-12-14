use crate::lsystem::model::{
    CachedDerived, DeriveInput, Frame, Geometry, Grammar, GrammarSource, LSystem, PulseTable,
    Recipe, TurtleInput,
};
use crate::lsystem::util::{
    build_empty_drawing, build_empty_emitter, build_empty_geometry, build_empty_scratch,
    build_mesh, derive_lsystem, interpret_turtle, parse_grammar,
};

fn build_recipe_key(recipe: &Recipe) -> Vec<u64> {
    let values = &recipe.values;
    let render = &recipe.render;
    let flags = u8::from(values.grow_angle)
        | (u8::from(values.grow_scale) << 1)
        | (u8::from(values.grow_move) << 2);
    let mut key: Vec<u64> = [
        recipe.growth,
        values.angle,
        values.step,
        values.scale,
        values.tropism,
        values.randomness,
        values.move_multiplier,
        values.angle_multiplier,
        values.scale_multiplier,
        render.start,
        render.end,
        render.offset,
        f64::from(render.radial),
        recipe.curve.tension,
        f64::from(recipe.curve.subdivisions),
        f64::from(flags),
    ]
    .iter()
    .map(|number| number.to_bits())
    .collect();
    key.push(values.seed);
    key.extend(recipe.params.values().map(|param| param.to_bits()));
    for pen in recipe.pens.values() {
        let section = &pen.section;
        key.extend(
            [
                pen.width,
                section.fold,
                section.ruffle.amplitude,
                section.ruffle.waves,
                section.ruffle.phase,
            ]
            .map(f64::to_bits),
        );
    }
    key
}

fn build_symbol_flags<'a>(keys: impl Iterator<Item = &'a String>) -> [bool; 128] {
    let mut flags = [false; 128];
    for key in keys {
        if let Some(ch) = key.chars().next().filter(char::is_ascii) {
            flags[ch as usize] = true;
        }
    }
    flags
}

fn build_derive_key(
    grammar: &Grammar,
    recipe: &Recipe,
    params: &[f64],
    values: &[f64; 3],
) -> Vec<u64> {
    let mut derive_key = vec![recipe.values.seed];
    if grammar.derive_uses.params {
        derive_key.extend(params.iter().map(|param| param.to_bits()));
    }
    if grammar.derive_uses.dynamic {
        derive_key.extend(
            [recipe.growth]
                .iter()
                .chain(values)
                .map(|value| value.to_bits()),
        );
    }
    derive_key
}

fn refresh_grammar(system: &mut LSystem, recipe: &Recipe) {
    let same_params = system.source.param_names.len() == recipe.params.len()
        && system
            .source
            .param_names
            .iter()
            .zip(recipe.params.keys())
            .all(|(existing, current)| existing == current);
    let changed = system.grammar.is_none()
        || system.source.premise != recipe.premise
        || system.source.rules != recipe.rules
        || !same_params;
    if !changed {
        return;
    }
    let param_names: Vec<String> = recipe.params.keys().cloned().collect();
    system.source = GrammarSource {
        premise: recipe.premise.clone(),
        rules: recipe.rules.clone(),
        param_names,
    };
    system.grammar = Some(parse_grammar(
        &system.source.premise,
        &system.source.rules,
        &system.source.param_names,
    ));
    system.derived = None;
    system.key.clear();
}

pub fn build_empty_lsystem() -> LSystem {
    LSystem {
        source: GrammarSource {
            premise: String::new(),
            rules: String::new(),
            param_names: Vec::new(),
        },
        grammar: None,
        derived: None,
        key: Vec::new(),
        epoch: 0,
        drawing: build_empty_drawing(),
        scratch: build_empty_scratch(),
        geometry: build_empty_geometry(),
        emitter: build_empty_emitter(),
    }
}

impl LSystem {
    pub fn epoch(&self) -> u64 {
        self.epoch
    }

    pub fn find_error(&self) -> Option<String> {
        match &self.grammar {
            Some(Err(error)) => Some(error.to_string()),
            _ => None,
        }
    }

    pub fn pulses(&self) -> Option<&PulseTable> {
        self.emitter.table.as_ref()
    }

    pub fn frames(&self) -> &[Frame] {
        &self.drawing.frames
    }

    pub fn geometry(&self) -> &Geometry {
        &self.geometry
    }

    pub fn update(&mut self, recipe: &Recipe) -> bool {
        refresh_grammar(self, recipe);
        let key = build_recipe_key(recipe);
        if key == self.key {
            return false;
        }
        self.key = key;
        self.epoch += 1;
        let Some(Ok(grammar)) = &self.grammar else {
            self.drawing = build_empty_drawing();
            self.geometry = build_empty_geometry();
            return true;
        };
        let params: Vec<f64> = recipe.params.values().copied().collect();
        let generations = recipe.growth.max(0.0).ceil() as u32;
        let values = [recipe.values.step, recipe.values.angle, recipe.values.scale];
        let derive_key = build_derive_key(grammar, recipe, &params, &values);
        let input = DeriveInput {
            grammar,
            generations,
            growth: recipe.growth,
            seed: recipe.values.seed,
            params: &params,
            values,
        };
        let derived = match self.derived.take() {
            Some(cached)
                if cached.key == derive_key && cached.derived.generation == generations =>
            {
                cached.derived
            }
            Some(cached) if cached.key == derive_key => {
                derive_lsystem(&input, Some(cached.derived))
            }
            _ => derive_lsystem(&input, None),
        };
        self.derived = Some(CachedDerived {
            key: derive_key,
            derived,
        });
        let Some(cached) = &self.derived else {
            return true;
        };
        let turtle_input = TurtleInput {
            grammar,
            derived: &cached.derived,
            values: &recipe.values,
            growth: recipe.growth,
            params: &params,
            module_symbols: build_symbol_flags(recipe.modules.keys()),
            pen_symbols: build_symbol_flags(recipe.pens.keys()),
        };
        interpret_turtle(&turtle_input, &mut self.drawing);
        build_mesh(recipe, &self.drawing, &mut self.scratch, &mut self.geometry);
        true
    }
}
