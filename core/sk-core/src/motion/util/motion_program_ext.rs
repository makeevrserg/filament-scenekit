use crate::motion::model::MotionProgram;

impl MotionProgram {
    pub(crate) fn select_curl_slot(&self) -> usize {
        self.curl.map_or(usize::MAX, |slot| slot.slot)
    }
}
