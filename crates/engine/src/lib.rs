//! InferenceWatch measurement engine.
//!
//! This crate must stay free of any web framework dependency so it can be
//! used as a library or through the `iw` CLI. See `docs/metrics.md` for the
//! exact definition of every metric.

/// Where a value came from. Every stored and displayed metric carries one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Provenance {
    /// Timed or counted by this engine on the client side of the connection.
    Measured,
    /// Taken from the provider's response, such as token usage or prices.
    ProviderReported,
    /// Computed from other values, or forecast before a run.
    Estimated,
}

impl Provenance {
    /// One-letter tag shown next to a metric in the UI and exports.
    pub const fn tag(self) -> char {
        match self {
            Self::Measured => 'M',
            Self::ProviderReported => 'R',
            Self::Estimated => 'E',
        }
    }
}

/// Engine version, shared with the CLI.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provenance_tags_are_distinct() {
        let tags = [
            Provenance::Measured.tag(),
            Provenance::ProviderReported.tag(),
            Provenance::Estimated.tag(),
        ];
        assert_eq!(tags, ['M', 'R', 'E']);
    }
}
