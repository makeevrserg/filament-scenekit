use crate::manifest::model::{ClonerDef, Select};
use crate::noise::util::hash01;

pub(crate) fn write_selection(def: &ClonerDef, count: usize, out: &mut Vec<usize>) {
    let slots = def.sources.len().max(1);
    out.clear();
    out.extend((0..count).map(|index| match def.select {
        Select::Random => {
            let raw_slot = (hash01(def.seed, index as u64, 0x5e1ec7) * slots as f32) as usize;
            raw_slot.min(slots - 1)
        }
        Select::Iterate | Select::Unsupported => index % slots,
    }));
}
