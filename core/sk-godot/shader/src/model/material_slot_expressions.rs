#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct MaterialSlotExpressions {
    pub(crate) base: Option<String>,
    pub(crate) emissive: Option<String>,
    pub(crate) opacity: Option<String>,
    pub(crate) bump: Option<String>,
}
