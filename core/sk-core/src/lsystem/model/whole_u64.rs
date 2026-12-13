use serde::{Deserialize, Deserializer, de::Error};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct WholeU64(pub(crate) u64);

impl<'de> Deserialize<'de> for WholeU64 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let number = f64::deserialize(deserializer)?;
        if number.fract() != 0.0 || number < 0.0 {
            return Err(D::Error::custom(format!(
                "expected a whole number, got {number}"
            )));
        }
        Ok(Self(number as u64))
    }
}
