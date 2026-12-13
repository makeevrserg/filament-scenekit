use crate::material::model::Kind;

impl Kind {
    pub fn as_suffix(self) -> &'static str {
        match self {
            Kind::Generated => "",
            Kind::Mesh => ".mesh",
            Kind::Instanced => ".instanced",
            Kind::Flow => ".flow",
            Kind::Motion => ".motion",
        }
    }

    pub fn as_name(self) -> &'static str {
        match self {
            Kind::Generated => "generated",
            Kind::Mesh => "mesh",
            Kind::Instanced => "instanced",
            Kind::Flow => "flow",
            Kind::Motion => "motion",
        }
    }
}
