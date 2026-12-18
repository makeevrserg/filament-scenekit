use crate::model::AuditView;
use crate::util::{
    add_summary_rows, clear_children, find_editor_color, find_editor_icon, select_severity_color,
    update_budget_toggle,
};
use godot::builtin::{Callable, Color, VarDictionary, Variant};
use godot::classes::control::SizeFlags;
use godot::classes::text_server::AutowrapMode;
use godot::classes::texture_rect::StretchMode;
use godot::classes::{
    Button, EditorInterface, HBoxContainer, HSeparator, Label, Node, Node3D, TextureRect,
};
use godot::meta::ToGodot;
use godot::obj::{Gd, NewAlloc, Singleton};
use sk_godot_audit::object::SkPerfAudit;
use sk_godot_manifest::util::ManifestReadExt;
use sk_godot_scene::node::SkScene;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub(crate) struct RefreshAuditUseCase {
    scene: Gd<Node3D>,
    view: RefCell<AuditView>,
    is_expanded: Rc<Cell<bool>>,
}

impl RefreshAuditUseCase {
    pub(crate) fn new(scene: &Gd<Node3D>, view: AuditView, is_expanded: &Rc<Cell<bool>>) -> Self {
        Self {
            scene: scene.clone(),
            view: RefCell::new(view),
            is_expanded: Rc::clone(is_expanded),
        }
    }

    fn build_jump_button(target: &Gd<Node>, hint: &str) -> Gd<Button> {
        let mut jump = Button::new_alloc();
        let name = target.get_name();
        jump.set_text(&name.to_string());
        jump.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        jump.set_tooltip_text(&format!("Select {name}\n{hint}"));
        let target = target.clone();
        let on_pressed = Callable::from_fn("sk_signal_reaction", move |_: &[&Variant]| {
            if target.is_instance_valid() && target.is_inside_tree() {
                EditorInterface::singleton().edit_node(&target);
            }
        });
        jump.clone().connect("pressed", &on_pressed);
        jump
    }

    fn build_finding_row(&self, entry: &VarDictionary) -> Gd<HBoxContainer> {
        let severity = match entry.read_text("severity").as_str() {
            "" => "LOW".to_owned(),
            text => text.to_owned(),
        };
        let hint = entry.read_text("hint");
        let mut row = HBoxContainer::new_alloc();
        let mut icon_rect = TextureRect::new_alloc();
        let icon_name = if severity == "HIGH" {
            "StatusError"
        } else {
            "StatusWarning"
        };
        icon_rect.set_texture(find_editor_icon(icon_name).as_ref());
        icon_rect.set_stretch_mode(StretchMode::KEEP_CENTERED);
        icon_rect.set_v_size_flags(SizeFlags::SHRINK_BEGIN);
        row.add_child(&icon_rect);
        let mut text = Label::new_alloc();
        text.set_text(&entry.read_text("message"));
        text.set_tooltip_text(&hint);
        text.set_autowrap_mode(AutowrapMode::WORD_SMART);
        text.set_h_size_flags(SizeFlags::EXPAND_FILL);
        text.add_theme_color_override("font_color", select_severity_color(&severity));
        row.add_child(&text);
        let target = entry
            .read_value_or_nil("node")
            .try_to::<Gd<Node>>()
            .ok()
            .filter(|node| node.is_instance_valid() && node.is_inside_tree())
            .filter(|node| node.instance_id() != self.scene.instance_id());
        if let Some(target) = target {
            row.add_child(&Self::build_jump_button(&target, &hint));
        }
        row
    }

    fn render(&self, audit: &VarDictionary) {
        let mut view = self.view.borrow_mut();
        update_budget_toggle(&mut view.budget_toggle, audit, self.is_expanded.get());
        clear_children(&mut view.summary_grid);
        clear_children(&mut view.findings_box);
        add_summary_rows(&mut view.summary_grid, &audit.read_section("summary"));
        let findings = audit.read_sections("findings");
        if findings.is_empty() {
            let mut ok = Label::new_alloc();
            ok.set_text("No mobile performance warnings.");
            ok.add_theme_color_override(
                "font_color",
                find_editor_color("success_color").unwrap_or(Color::from_rgb(0.55, 0.85, 0.55)),
            );
            view.findings_box.add_child(&ok);
            return;
        }
        view.findings_box.add_child(&HSeparator::new_alloc());
        for entry in &findings {
            view.findings_box.add_child(&self.build_finding_row(entry));
        }
    }

    pub(crate) fn invoke(&self, audit_override: Option<VarDictionary>) {
        if !self.scene.is_instance_valid() {
            return;
        }
        let audit = audit_override
            .filter(|audit| !audit.is_empty())
            .unwrap_or_else(|| {
                SkScene::audited_of(&self.scene)
                    .map(|audited| SkPerfAudit::audit(&audited))
                    .unwrap_or_default()
            });
        self.scene.clone().set("last_audit", &audit.to_variant());
        self.render(&audit);
    }
}
