#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CurrentLayerState<'a> {
    pub layer: &'a str,
    pub state: &'a str,
}
