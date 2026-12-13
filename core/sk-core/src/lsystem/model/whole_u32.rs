use serde::{Deserialize, Deserializer, de::Error};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct WholeU32(pub(crate) u32);

impl<'de> Deserialize<'de> for WholeU32 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let number = f64::deserialize(deserializer)?;
        if number.fract() != 0.0 || number < 0.0 {
            return Err(D::Error::custom(format!(
                "expected a whole number, got {number}"
            )));
        }
        if number > f64::from(u32::MAX) {
            return Err(D::Error::custom(format!("{number} does not fit u32")));
        }
        Ok(Self(number as u32))
    }
}
