use crate::pack::model::PackError;
use sk_api::session::model::{PreparedSession, Session, SessionError};
use sk_api::v1::command::Action;
use sk_api::v1::{Command, SetMotion};

pub(crate) fn enable_all_motion(session: &mut Session) -> Result<(), SessionError> {
    let datablocks = (0..session.build_description().datablocks.len() as u32).collect();
    session.apply(Command {
        action: Some(Action::SetMotion(SetMotion { datablocks })),
    })
}

pub(crate) fn bake_curl_paths(packed: &str) -> Result<Vec<Vec<u8>>, PackError> {
    let prepared =
        PreparedSession::load(packed, &[]).map_err(|source| PackError::BakeCurl { source })?;
    let datablocks: Vec<u32> = (0..prepared.build_description().datablocks.len() as u32).collect();
    let session = prepared.start(&datablocks);
    Ok(session.scene().collect_baked_curl_binaries())
}
