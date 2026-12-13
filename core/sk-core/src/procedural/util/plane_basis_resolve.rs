use crate::procedural::model::PlaneBasis;

pub(crate) fn resolve_plane_basis(orientation: &str) -> PlaneBasis {
    match orientation {
        "negY" => PlaneBasis {
            u_axis: [1.0, 0.0, 0.0],
            v_axis: [0.0, 0.0, 1.0],
            normal: [0.0, -1.0, 0.0],
        },
        "posX" => PlaneBasis {
            u_axis: [0.0, 1.0, 0.0],
            v_axis: [0.0, 0.0, 1.0],
            normal: [1.0, 0.0, 0.0],
        },
        "negX" => PlaneBasis {
            u_axis: [0.0, 0.0, 1.0],
            v_axis: [0.0, 1.0, 0.0],
            normal: [-1.0, 0.0, 0.0],
        },
        "negZ" => PlaneBasis {
            u_axis: [0.0, 1.0, 0.0],
            v_axis: [1.0, 0.0, 0.0],
            normal: [0.0, 0.0, -1.0],
        },
        "posZ" => PlaneBasis {
            u_axis: [1.0, 0.0, 0.0],
            v_axis: [0.0, 1.0, 0.0],
            normal: [0.0, 0.0, 1.0],
        },
        _ => PlaneBasis {
            u_axis: [1.0, 0.0, 0.0],
            v_axis: [0.0, 0.0, -1.0],
            normal: [0.0, 1.0, 0.0],
        },
    }
}

pub(crate) fn find_plane_size_axis(orientation: &str, index: usize) -> Option<usize> {
    let basis = resolve_plane_basis(orientation);
    let direction = match index {
        0 => basis.u_axis,
        1 => basis.v_axis,
        _ => return None,
    };
    direction.iter().position(|component| *component != 0.0)
}
