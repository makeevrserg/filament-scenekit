use crate::graph::model::Ty;

impl Ty {
    pub(crate) fn as_mat_type(self) -> &'static str {
        match self {
            Ty::F => "float",
            Ty::F3 => "float3",
            Ty::F4 => "float4",
        }
    }

    pub(crate) fn count_components(self) -> usize {
        match self {
            Ty::F => 1,
            Ty::F3 => 3,
            Ty::F4 => 4,
        }
    }
}
