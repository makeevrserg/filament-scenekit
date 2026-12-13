#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub material: Option<String>,
    pub start: u32,
    pub count: u32,
}
