use crate::model::{Exchange, FrameView};
use prost::Message as _;

impl Exchange {
    pub(crate) fn publish(&mut self, module_colors: bool) -> FrameView {
        let Exchange {
            session, message, ..
        } = self;
        let published = session.update_frame(module_colors);
        message.clear();
        published.frame.encode_raw(message);
        FrameView {
            message_address: message.as_ptr().expose_provenance() as u64,
            message_length: message.len() as u32,
            data_address: published.data.as_ptr().expose_provenance() as u64,
            data_length: published.data.len() as u32,
            revision: published.frame.revision,
            changed: published.changed,
        }
    }
}
