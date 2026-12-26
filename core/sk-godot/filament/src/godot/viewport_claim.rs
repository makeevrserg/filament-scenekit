use crate::model::FilamentStartError;
use godot::builtin::Variant;
use godot::classes::{Node, Node3D};
use godot::meta::ToGodot;
use godot::obj::{Gd, InstanceId};

pub(crate) struct ViewportClaim {
    target: Gd<Node>,
}

impl ViewportClaim {
    pub(crate) fn find_owner(target: &Gd<Node>) -> Option<Gd<Node>> {
        if !target.has_meta(Self::OWNER_META) {
            return None;
        }
        let id = target
            .get_meta(Self::OWNER_META)
            .try_to::<i64>()
            .ok()
            .and_then(InstanceId::try_from_i64)?;
        let owner = Gd::<Node>::try_from_instance_id(id).ok()?;
        owner.is_inside_tree().then_some(owner)
    }

    pub(crate) fn take(
        mut target: Gd<Node>,
        scene: &Gd<Node3D>,
    ) -> Result<Self, FilamentStartError> {
        if let Some(owner) = Self::find_owner(&target) {
            return Err(FilamentStartError::ViewportTaken {
                owner: owner.get_name().to_string(),
            });
        }
        target.set_meta(
            Self::OWNER_META,
            &scene.instance_id().to_i64().to_variant(),
        );
        Ok(Self { target })
    }

    const OWNER_META: &str = "_sk_filament_scene";
}

impl Drop for ViewportClaim {
    fn drop(&mut self) {
        if self.target.is_instance_valid() {
            self.target.set_meta(Self::OWNER_META, &Variant::nil());
        }
    }
}
