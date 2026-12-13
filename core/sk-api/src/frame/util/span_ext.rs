use crate::v1::Span;
use std::ops::Range;

pub(crate) fn build_span(range: Range<usize>) -> Span {
    Span {
        offset: range.start as u32,
        length: range.len() as u32,
    }
}

impl Span {
    pub fn to_range(&self) -> Range<usize> {
        self.offset as usize..self.offset as usize + self.length as usize
    }
}

pub fn select_span_slice<'a>(span: Option<&Span>, data: &'a [u8]) -> &'a [u8] {
    span.and_then(|span| data.get(span.to_range()))
        .unwrap_or_default()
}
