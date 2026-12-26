use crate::model::SurfaceView;
use godot::builtin::{Projection, Vector2, Vector2i};
use godot::classes::camera_3d::{KeepAspect, ProjectionType};
use godot::classes::{Camera3D, Node3D, SubViewport, Viewport};
use godot::obj::Gd;
use sk_godot_renderer::model::{FrameSize, ViewCamera};

fn compute_frame_pixels(viewport: &Gd<Viewport>) -> Vector2i {
    if let Ok(sub_viewport) = viewport.clone().try_cast::<SubViewport>() {
        return sub_viewport.get_size();
    }
    let visible = viewport.get_visible_rect().size;
    (visible * viewport.get_stretch_transform().scale()).round().to_vector2i()
}

fn compute_frame_size(pixels: Vector2i) -> Option<FrameSize> {
    let size = FrameSize {
        width: u32::try_from(pixels.x).ok()?,
        height: u32::try_from(pixels.y).ok()?,
    };
    (size.width > 0 && size.height > 0).then_some(size)
}

fn build_frame_projection(camera: &Gd<Camera3D>, visible: Vector2, pixels: Vector2i) -> Projection {
    let projection = camera.get_camera_projection();
    let aspect = pixels.to_vector2().aspect();
    let keeps_height = camera.get_keep_aspect_mode() == KeepAspect::HEIGHT;
    if camera.get_projection() == ProjectionType::FRUSTUM && !keeps_height {
        return Projection::from_diagonal(visible.aspect(), aspect, 1.0, 1.0) * projection;
    }
    let fitted = Vector2::new(visible.y * aspect, visible.x / aspect);
    let gap = (fitted - visible).abs();
    if gap.x.min(gap.y) <= 1.0 {
        return projection;
    }
    let stretch = visible.aspect() / aspect;
    let fit = if keeps_height {
        Projection::from_diagonal(stretch, 1.0, 1.0, 1.0)
    } else {
        Projection::from_diagonal(1.0, 1.0 / stretch, 1.0, 1.0)
    };
    fit * projection
}

pub(crate) fn build_surface_view(
    scene: &Gd<Node3D>,
    viewport: &Gd<Viewport>,
) -> Option<SurfaceView> {
    let camera = viewport.get_camera_3d()?;
    let pixels = compute_frame_pixels(viewport);
    let size = compute_frame_size(pixels)?;
    let to_scene = scene.get_global_transform().affine_inverse();
    let view = to_scene * camera.get_camera_transform();
    if !view.is_finite() {
        return None;
    }
    let right = view.basis.col_a();
    let up = view.basis.col_b();
    let back = view.basis.col_c();
    let origin = view.origin;
    let visible = viewport.get_visible_rect().size;
    let columns = build_frame_projection(&camera, visible, pixels).cols;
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
