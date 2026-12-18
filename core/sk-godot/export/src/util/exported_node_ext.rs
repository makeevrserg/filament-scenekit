use crate::model::ExportedNode;

impl ExportedNode {
    pub(crate) fn build_pointer(&self) -> String {
        let id = self.id.clone().unwrap_or_default();
        match self.kind.as_str() {
            "effector" => format!("/effectors/{id}"),
            "field" => format!("/fields/{id}"),
            "cloner" | "lsystem" => format!("/generators/{id}"),
            "light" => format!("/lights/{id}"),
            "camera" => format!("/cameras/{id}"),
            "deformer" => format!("/deformers/{id}"),
            _ => format!("/node/{}", self.uid),
        }
    }
}
