use sk_api::session::model::Session;

pub(crate) struct Exchange {
    pub(crate) session: Session,
    pub(crate) message: Vec<u8>,
    pub(crate) geometry: Vec<u8>,
}
