use crate::motion::model::MotionProgram;

pub(crate) struct ClonerTarget<'a> {
    pub(crate) node: usize,
    pub(crate) motion: Option<&'a MotionProgram>,
}
