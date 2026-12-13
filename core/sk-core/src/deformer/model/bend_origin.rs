use serde::Deserialize;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BendOrigin {
    #[default]
    Bottom,
    Top,
    #[serde(rename = "centerC")]
    CenterC,
    #[serde(rename = "centerS")]
    CenterS,
}
