//! Where Verso's links lead. This is a fork: its source, releases and problem
//! reports are its own, at the workspace's `repository` in `Cargo.toml`. The
//! address of the project it comes from is only here.

/// This version's source, which its licence (AGPLv3 §13) has to offer.
pub const SOURCE: &str = env!("CARGO_PKG_REPOSITORY");
/// Where a problem report is sent, by the reader.
pub const NEW_ISSUE: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/issues/new");
/// The Verso this is a fork of.
pub const ORIGINAL: &str = "https://github.com/ShaderCompilation/Verso";

/// `link` as someone types it: browsers add the scheme.
pub fn shown(link: &str) -> &str {
    link.strip_prefix("https://").unwrap_or(link)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A merge from the original project must not bring its addresses back.
    #[test]
    fn links_lead_to_the_fork() {
        assert_eq!(SOURCE, "https://github.com/yurasmetanka/Verso");
        assert_eq!(shown(NEW_ISSUE), "github.com/yurasmetanka/Verso/issues/new");
        assert_ne!(SOURCE, ORIGINAL);
    }
}
