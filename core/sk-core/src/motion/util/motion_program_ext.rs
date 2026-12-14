use crate::motion::model::MotionProgram;

impl MotionProgram {
    pub(crate) fn select_curl_slot(&self) -> Option<usize> {
        self.curl.map(|slot| slot.slot)
    }
}
