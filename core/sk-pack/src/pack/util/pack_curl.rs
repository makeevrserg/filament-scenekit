use crate::pack::model::PackError;
use sk_api::session::model::{Session, SessionError};
use sk_api::v1::command::Action;
use sk_api::v1::{Command, SetMotion};
use sk_core::manifest::model::BakedCurlPaths;

pub(crate) fn enable_all_motion(session: &mut Session) -> Result<(), SessionError> {
    let datablocks = (0..session.build_description().datablocks.len() as u32).collect();
    session.apply(Command {
        action: Some(Action::SetMotion(SetMotion { datablocks })),
    })
}

pub(crate) fn bake_curl_paths(packed: &str) -> Result<Vec<BakedCurlPaths>, PackError> {
    let mut session = Session::load(packed).map_err(|source| PackError::BakeCurl { source })?;
    enable_all_motion(&mut session).map_err(|source| PackError::BakeCurl { source })?;
    Ok(session.scene().collect_baked_curl_paths())
}
