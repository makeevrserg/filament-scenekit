use crate::model::RendererStatus;

pub fn format_renderer_status(status: &RendererStatus) -> String {
    match status {
        RendererStatus::Preparing => {
            "Filament is preparing the scene. Until then this is the Godot preview.".to_owned()
        }
        RendererStatus::Updating => {
            "Filament is preparing the last change. Until then this is the previous version."
                .to_owned()
        }
        RendererStatus::Showing => "Drawn by Filament".to_owned(),
        RendererStatus::Failed { reason } => {
            format!("Filament cannot draw this scene, so this is the Godot preview.\n{reason}")
        }
    }
}
