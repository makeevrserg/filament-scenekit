use crate::binding::model::{BindingEntry, BindingError, Bindings};
use crate::value::model::Value;
use std::collections::HashMap;

fn coerce_binding_value(
    kinds: &HashMap<String, String>,
    id: &str,
    value: Value,
) -> Result<Value, BindingError> {
    let kind = kinds
        .get(id)
        .ok_or_else(|| BindingError::Unknown { id: id.to_string() })?;
    let coerced = match (kind.as_str(), value) {
        ("trigger", _) => return Err(BindingError::IsTrigger { id: id.to_string() }),
        ("bool", input) => Value::Bool(input.is_truthy()),
        ("number", input) => Value::Number(input.to_number()),
        ("enum" | "string" | "text", Value::Text(text)) => Value::Text(text),
        (_, input) => input,
    };
    Ok(coerced)
}

impl Bindings {
    pub(crate) fn is_fired(&self, id: &str) -> bool {
        self.fired.contains(id)
    }

    pub(crate) fn find_value(&self, id: &str) -> Option<Value> {
        if self.kinds.get(id).map(String::as_str) == Some("trigger") {
            return Some(Value::Bool(self.is_fired(id)));
        }
        self.values.get(id).cloned()
    }

    pub(crate) fn find_current(&self, id: &str) -> Option<Value> {
        if let Some(entry) = self.queued.iter().rev().find(|entry| entry.id == id) {
            return Some(entry.value.clone());
        }
        self.find_value(id)
    }

    pub(crate) fn find_var(&self, name: &str) -> Option<Value> {
        self.find_value(name.strip_prefix("bindings.").unwrap_or(name))
    }

    pub(crate) fn collect_all(&self) -> Vec<BindingEntry> {
        self.order
            .iter()
            .filter_map(|id| {
                Some(BindingEntry {
                    id: id.clone(),
                    value: self.find_current(id)?,
                })
            })
            .collect()
    }

    pub(crate) fn queue(&mut self, id: &str, value: Value) -> Result<(), BindingError> {
        let coerced = coerce_binding_value(&self.kinds, id, value)?;
        self.queued.push(BindingEntry {
            id: id.to_string(),
            value: coerced,
        });
        Ok(())
    }

    pub(crate) fn reset(&mut self, id: &str) {
        if let Some(default_value) = self.defaults.get(id).cloned() {
            self.values.insert(id.to_string(), default_value);
        }
    }

    pub(crate) fn write(&mut self, id: &str, value: Value) {
        if let Ok(coerced) = coerce_binding_value(&self.kinds, id, value) {
            self.values.insert(id.to_string(), coerced);
        }
    }

    pub(crate) fn trigger(&mut self, id: &str) {
        if self.kinds.get(id).map(String::as_str) == Some("trigger") {
            self.pending.insert(id.to_string());
        }
    }

    pub(crate) fn fire(&mut self, id: &str) -> Result<(), BindingError> {
        match self.kinds.get(id).map(String::as_str) {
            Some("trigger") => {
                self.pending.insert(id.to_string());
                Ok(())
            }
            Some(_) => Err(BindingError::NotTrigger { id: id.to_string() }),
            None => Err(BindingError::Unknown { id: id.to_string() }),
        }
    }

    pub(crate) fn begin_step(&mut self, apply_inputs: bool) {
        if !apply_inputs {
            return;
        }
        for entry in std::mem::take(&mut self.queued) {
            self.values.insert(entry.id, entry.value);
        }
        self.fired = std::mem::take(&mut self.pending);
    }

    pub(crate) fn end_step(&mut self) {
        self.fired.clear();
    }
}
