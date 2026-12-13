#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Item {
    pub(crate) symbol: char,
    pub(crate) level: u32,
    pub(crate) id: u64,
    pub(crate) rnd: f64,
    pub(crate) args_at: u32,
    pub(crate) args_len: u32,
    pub(crate) source: Source,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Source {
    Premise(u32),
    Rule {
        rule: u32,
        module: u32,
        context: u32,
    },
}
