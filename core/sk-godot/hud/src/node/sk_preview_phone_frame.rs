use godot::builtin::{Color, Rect2, Vector2};
use godot::classes::notify::ControlNotification;
use godot::classes::{Control, IControl};
use godot::obj::{Base, WithBaseField};
use godot::register::{GodotClass, godot_api};

#[derive(GodotClass)]
#[class(tool, init, base = Control, rename = SKPreviewPhoneFrame)]
pub struct SkPreviewPhoneFrame {
    base: Base<Control>,
}

impl SkPreviewPhoneFrame {
    fn draw_frame(&mut self) {
        let viewport = self.base().get_size();
        if viewport.x <= 1.0 || viewport.y <= 1.0 {
            return;
        }
        let mut frame_h = viewport.y;
        let mut frame_w = frame_h * Self::PHONE_ASPECT;
        if frame_w > viewport.x {
            frame_w = viewport.x;
            frame_h = frame_w / Self::PHONE_ASPECT;
        }
        let left = (viewport.x - frame_w) * 0.5;
        let top = (viewport.y - frame_h) * 0.5;
        let shade = Color::from_rgba(0.0, 0.0, 0.0, 0.56);
        let border = Color::from_rgba(1.0, 1.0, 1.0, 0.18);
        let mut canvas = self.base_mut();
        if left > 0.5 {
            canvas.draw_rect(Rect2::from_components(0.0, 0.0, left, viewport.y), shade);
            canvas.draw_rect(
                Rect2::from_components(left + frame_w, 0.0, viewport.x - left - frame_w, viewport.y),
                shade,
            );
            canvas.draw_line(Vector2::new(left, top), Vector2::new(left, top + frame_h), border);
            canvas.draw_line(
                Vector2::new(left + frame_w, top),
                Vector2::new(left + frame_w, top + frame_h),
                border,
            );
        }
        if top > 0.5 {
            canvas.draw_rect(Rect2::from_components(left, 0.0, frame_w, top), shade);
            canvas.draw_rect(
                Rect2::from_components(left, top + frame_h, frame_w, viewport.y - top - frame_h),
                shade,
            );
            canvas.draw_line(Vector2::new(left, top), Vector2::new(left + frame_w, top), border);
            canvas.draw_line(
                Vector2::new(left, top + frame_h),
                Vector2::new(left + frame_w, top + frame_h),
                border,
            );
        }
    }

    const PHONE_ASPECT: f32 = 1206.0 / 2622.0;
}

#[godot_api]
impl IControl for SkPreviewPhoneFrame {
    fn on_notification(&mut self, what: ControlNotification) {
        match what {
            ControlNotification::RESIZED => self.base_mut().queue_redraw(),
            ControlNotification::DRAW => self.draw_frame(),
            _ => {}
        }
    }
}
