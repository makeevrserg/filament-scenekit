use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum FindingSeverity {
    High,
    Med,
    Low,
}

impl fmt::Display for FindingSeverity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::High => "HIGH",
            Self::Med => "MED",
            Self::Low => "LOW",
        };
        formatter.write_str(text)
    }
}
