use godot::builtin::Variant;
use godot::classes::Texture2D;
use godot::obj::Gd;
use sk_core::audit::model::TextureFinding;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct MaterialAnalysis {
    pub(crate) frag_octaves: i64,
    pub(crate) requested_vtx_slots: i64,
    pub(crate) noise_names: Vec<String>,
    pub(crate) has_vertex_noise: bool,
    pub(crate) oversized_textures: Vec<OversizedTexture>,
    pub(crate) texture_findings: Vec<TextureAuditEntry>,
    pub(crate) textures: Vec<Gd<Texture2D>>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct OversizedTexture {
    pub(crate) id: Variant,
    pub(crate) width: i64,
    pub(crate) height: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TextureAuditEntry {
    pub(crate) id: Variant,
    pub(crate) is_opacity_slot: bool,
    pub(crate) findings: Vec<TextureFinding>,
}
