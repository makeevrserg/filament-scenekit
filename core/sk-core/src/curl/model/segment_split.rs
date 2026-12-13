use crate::curl::model::TraceSegment;

pub(crate) struct SegmentSplit<'a> {
    pub(crate) head: TraceSegment<'a>,
    pub(crate) tail: TraceSegment<'a>,
}
