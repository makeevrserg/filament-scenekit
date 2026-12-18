use crate::godot::LooseBlockWarnings;
use crate::plugin::SkInspector;
use crate::usecase::EditorExportUseCase;
use godot::builtin::Callable;
use godot::classes::{EditorInterface, EditorPlugin, IEditorPlugin, Node, Object};
use godot::obj::{Base, Gd, NewGd, Singleton, WithBaseField};
use godot::register::{GodotClass, godot_api};
use godot::signal::ConnectHandle;
use sk_godot_block::util::classify_block_node;
use sk_godot_scene::node::SkScene;
use sk_godot_scene::util::collect_scenekit_group_scenes;
use std::rc::Rc;

#[derive(GodotClass)]
#[class(tool, init, base = EditorPlugin, rename = SKPlugin)]
pub struct SkPlugin {
    base: Base<EditorPlugin>,
    inspector: Option<Gd<SkInspector>>,
    tree_link: Option<ConnectHandle>,
}

impl SkPlugin {
    fn adopt_loose_block(node: Gd<Node>) {
        let Some(mut block) = classify_block_node(&node) else {
            return;
        };
        if SkScene::nearest(&node).is_none() {
            block.set_warnings(Some(Rc::new(LooseBlockWarnings)));
        }
    }

    fn connect_undo_redo(&self, callable: &Callable) {
        let Some(undo_redo) = self.base().get_undo_redo() else {
            return;
        };
        let mut manager = undo_redo.upcast::<Object>();
        for signal in Self::UNDO_REDO_SIGNALS {
            manager.connect(signal, callable);
        }
    }

    fn disconnect_undo_redo(&self, callable: &Callable) {
        let Some(undo_redo) = self.base().get_undo_redo() else {
            return;
        };
        let mut manager = undo_redo.upcast::<Object>();
        for signal in Self::UNDO_REDO_SIGNALS {
            if manager.is_connected(signal, callable) {
                manager.disconnect(signal, callable);
            }
        }
    }

    const MENU_EXPORT: &'static str = "SceneKit: Export";
    const UNDO_REDO_SIGNALS: [&'static str; 2] = ["history_changed", "version_changed"];
}

#[godot_api]
impl SkPlugin {
    #[func]
    fn export_current(&self) {
        EditorExportUseCase::new(EditorInterface::singleton()).invoke();
    }

    #[func]
    fn mark_scenes_dirty(&self) {
        let tree = self.base().get_tree();
        for mut scene in collect_scenekit_group_scenes(&tree) {
            scene.call("mark_dirty", &[]);
        }
    }
}

#[godot_api]
impl IEditorPlugin for SkPlugin {
    fn enter_tree(&mut self) {
        let inspector = SkInspector::new_gd();
        self.base_mut().add_inspector_plugin(&inspector);
        self.inspector = Some(inspector);
        let this = self.to_gd();
        let export_callable = Callable::from_object_method(&this, "export_current");
        self.base_mut()
            .add_tool_menu_item(Self::MENU_EXPORT, &export_callable);
        let dirty_callable = Callable::from_object_method(&this, "mark_scenes_dirty");
        self.connect_undo_redo(&dirty_callable);
        let tree = self.base().get_tree();
        self.tree_link = Some(tree.signals().node_added().connect(Self::adopt_loose_block));
    }

    fn exit_tree(&mut self) {
        let dirty_callable = Callable::from_object_method(&self.to_gd(), "mark_scenes_dirty");
        self.disconnect_undo_redo(&dirty_callable);
        if let Some(link) = self.tree_link.take().filter(ConnectHandle::is_connected) {
            link.disconnect();
        }
        self.base_mut().remove_tool_menu_item(Self::MENU_EXPORT);
        if let Some(inspector) = self.inspector.take() {
            self.base_mut().remove_inspector_plugin(&inspector);
        }
    }
}
