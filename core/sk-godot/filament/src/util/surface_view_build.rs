use crate::model::SurfaceView;
use godot::classes::{Node3D, Viewport};
use godot::obj::Gd;
use sk_godot_renderer::model::{FrameSize, ViewCamera};

pub(crate) fn build_surface_view(
    scene: &Gd<Node3D>,
    viewport: &Gd<Viewport>,
) -> Option<SurfaceView> {
    let camera = viewport.get_camera_3d()?;
    let texture = viewport.get_texture()?;
    let size = FrameSize {
        width: u32::try_from(texture.get_width()).ok()?,
        height: u32::try_from(texture.get_height()).ok()?,
    };
    if size.width == 0 || size.height == 0 {
        return None;
    }
    let to_scene = scene.get_global_transform().affine_inverse();
    let view = to_scene * camera.get_camera_transform();
    if !view.is_finite() {
        return None;
    }
    let right = view.basis.col_a();
    let up = view.basis.col_b();
    let back = view.basis.col_c();
    let origin = view.origin;
    let columns = camera.get_camera_projection().cols;
    let numbers = columns
        .iter()
        .flat_map(|column| [column.x, column.y, column.z, column.w].map(f64::from));
    let mut projection = [0.0; 16];
    for (slot, number) in projection.iter_mut().zip(numbers) {
        *slot = number;
    }
    Some(SurfaceView {
        camera: ViewCamera {
            model: [
                right.x, right.y, right.z, 0.0, up.x, up.y, up.z, 0.0, back.x, back.y, back.z,
                0.0, origin.x, origin.y, origin.z, 1.0,
            ],
            projection,
            near: f64::from(camera.get_near()),
            far: f64::from(camera.get_far()),
        },
        size,
    })
}
