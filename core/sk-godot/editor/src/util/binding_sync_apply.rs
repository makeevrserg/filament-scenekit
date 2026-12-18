use crate::model::BindingSync;
use std::cell::RefCell;
use std::rc::Rc;

pub(crate) fn apply_binding_syncs(syncs: &Rc<RefCell<Vec<BindingSync>>>) {
    for sync in syncs.borrow().iter() {
        sync.apply();
    }
}
