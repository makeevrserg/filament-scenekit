use crate::model::RenderRequest;
use crate::util::append_command;

impl RenderRequest {
    pub(crate) fn append(self, newer: RenderRequest) -> RenderRequest {
        if newer.scene.is_some() {
            return RenderRequest {
                view: newer.view.or(self.view),
                ..newer
            };
        }
        RenderRequest {
            scene: self.scene,
            commands: newer.commands.into_iter().fold(self.commands, append_command),
            view: newer.view.or(self.view),
            should_draw: newer.should_draw,
        }
    }
}
