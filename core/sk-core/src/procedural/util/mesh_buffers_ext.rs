use crate::procedural::model::MeshBuffers;

impl MeshBuffers {
    pub fn flip_v(&mut self) {
        let (pairs, _) = self.uvs.as_chunks_mut::<2>();
        for [_, v] in pairs {
            *v = 1.0 - *v;
        }
        for value in &mut self.tangents {
            *value = value.saturating_neg();
        }
    }

    pub fn compute_bounds(&self) -> [f32; 6] {
        let initial = [
            f32::MAX,
            f32::MAX,
            f32::MAX,
            -f32::MAX,
            -f32::MAX,
            -f32::MAX,
        ];
        let (points, _) = self.positions.as_chunks::<3>();
        points.iter().fold(
            initial,
            |[min_x, min_y, min_z, max_x, max_y, max_z], point| {
                [
                    min_x.min(point[0]),
                    min_y.min(point[1]),
                    min_z.min(point[2]),
                    max_x.max(point[0]),
                    max_y.max(point[1]),
                    max_z.max(point[2]),
                ]
            },
        )
    }
}
