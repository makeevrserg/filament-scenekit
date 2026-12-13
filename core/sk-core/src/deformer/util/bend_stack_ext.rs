use crate::deformer::model::BendStack;

impl BendStack {
    pub fn apply(&self, positions: &mut [f32], normals: &mut [f32]) {
        let (position_chunks, _) = positions.as_chunks_mut::<3>();
        let (normal_chunks, _) = normals.as_chunks_mut::<3>();
        for step in &self.steps {
            for (index, position) in position_chunks.iter_mut().enumerate() {
                step.bend
                    .apply(&step.frame, position, normal_chunks.get_mut(index));
            }
        }
    }
}
