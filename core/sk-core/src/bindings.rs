use std::collections::{HashMap, HashSet};

use crate::manifest::{BindingDef, TypedValue};
use crate::value::Value;

#[derive(Clone)]
pub(crate) struct Bindings {
    order: Vec<String>,
    kinds: HashMap<String, String>,
    values: HashMap<String, Value>,
    defaults: HashMap<String, Value>,
    queued: Vec<(String, Value)>,
    pending: HashSet<String>,
    fired: HashSet<String>,
}

impl Bindings {
    pub(crate) fn new(defs: &[BindingDef]) -> Self {
        let mut values = HashMap::new();
        let mut kinds = HashMap::new();
        for def in defs {
            kinds.insert(def.id.clone(), def.kind.clone());
            let value = typed(&def.default).unwrap_or(match def.kind.as_str() {
                "bool" | "trigger" => Value::Bool(false),
                "enum" | "string" | "text" => Value::Text(def.options.first().cloned().unwrap_or_default()),
                _ => Value::Number(0.0),
            });
            values.insert(def.id.clone(), value);
        }
        Self {
            order: defs.iter().map(|d| d.id.clone()).collect(),
            kinds,
            defaults: values.clone(),
            values,
            queued: Vec::new(),
            pending: HashSet::new(),
            fired: HashSet::new(),
        }
    }

    pub(crate) fn queue(&mut self, id: &str, value: Value) -> Result<(), String> {
        let value = self.check(id, value)?;
        self.queued.push((id.to_string(), value));
        Ok(())
    }

    fn set(&mut self, id: &str, value: Value) -> Result<(), String> {
        let value = self.check(id, value)?;
        self.values.insert(id.to_string(), value);
        Ok(())
    }

    fn check(&self, id: &str, value: Value) -> Result<Value, String> {
        let kind = self.kinds.get(id).ok_or_else(|| format!("unknown binding {id}"))?;
        let value = match (kind.as_str(), value) {
            ("trigger", _) => return Err(format!("{id} is a trigger, fire it")),
            ("bool", v) => Value::Bool(v.truthy()),
            ("number", v) => Value::Number(v.number()),
            ("enum" | "string" | "text", Value::Text(s)) => Value::Text(s),
            (_, v) => v,
        };
        Ok(value)
    }

    pub(crate) fn reset(&mut self, id: &str) {
        if let Some(v) = self.defaults.get(id).cloned() {
            self.values.insert(id.to_string(), v);
        }
    }

    pub(crate) fn write(&mut self, id: &str, value: Value) {
        if self.kinds.contains_key(id) {
            let _ = self.set(id, value);
        }
    }

    pub(crate) fn fire(&mut self, id: &str) -> Result<(), String> {
        match self.kinds.get(id).map(String::as_str) {
            Some("trigger") => {
                self.pending.insert(id.to_string());
                Ok(())
            }
            Some(_) => Err(format!("{id} is not a trigger")),
            None => Err(format!("unknown binding {id}")),
        }
    }

    pub(crate) fn begin_step(&mut self, apply_inputs: bool) {
        if apply_inputs {
            for (id, value) in std::mem::take(&mut self.queued) {
                self.values.insert(id, value);
            }
            self.fired = std::mem::take(&mut self.pending);
        }
    }

    pub(crate) fn end_step(&mut self) {
        self.fired.clear();
    }

    pub(crate) fn fired(&self, id: &str) -> bool {
        self.fired.contains(id)
    }

    pub(crate) fn get(&self, id: &str) -> Option<Value> {
        if self.kinds.get(id).map(String::as_str) == Some("trigger") {
            return Some(Value::Bool(self.fired(id)));
        }
        self.values.get(id).cloned()
    }

    pub(crate) fn current(&self, id: &str) -> Option<Value> {
        if let Some((_, v)) = self.queued.iter().rev().find(|(k, _)| k == id) {
            return Some(v.clone());
        }
        self.get(id)
    }

    pub(crate) fn var(&self, name: &str) -> Option<Value> {
        self.get(name.strip_prefix("bindings.").unwrap_or(name))
    }

    pub(crate) fn all(&self) -> Vec<(String, Value)> {
        self.order.iter().filter_map(|id| Some((id.clone(), self.current(id)?))).collect()
    }
}

pub(crate) fn typed(value: &TypedValue) -> Option<Value> {
    Value::from_json(&value.value)
}
