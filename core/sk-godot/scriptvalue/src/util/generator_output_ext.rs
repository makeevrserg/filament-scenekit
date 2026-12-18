use crate::util::insert_entry;
use godot::builtin::{GString, VarArray, VarDictionary};
use godot::meta::ToGodot;
use sk_core::scene::model::GeneratorOutput;

pub trait GeneratorOutputExt {
    fn to_var_array(&self) -> VarArray;
}

impl GeneratorOutputExt for [GeneratorOutput] {
    fn to_var_array(&self) -> VarArray {
        let mut out = VarArray::new();
        for generator in self {
            let mut modules = VarArray::new();
            for module in &generator.modules {
                let mut entry = VarDictionary::new();
                insert_entry(&mut entry, "symbol", GString::from(module.symbol.as_str()));
                insert_entry(
                    &mut entry,
                    "datablock",
                    GString::from(module.datablock.as_str()),
                );
                insert_entry(&mut entry, "count", module.transforms.len() as i64);
                modules.push(&entry.to_variant());
            }
            let mut entry = VarDictionary::new();
            insert_entry(&mut entry, "id", GString::from(generator.id.as_str()));
            insert_entry(&mut entry, "node", GString::from(generator.node.as_str()));
            insert_entry(&mut entry, "modules", modules);
            out.push(&entry.to_variant());
        }
        out
    }
}
