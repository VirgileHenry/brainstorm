pub mod etb;

use crate::Node;

/// A replacement effect replaces entirely one event with another.
///
/// See also <https://mtg.fandom.com/wiki/Replacement_effect>
#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(boseiju_derive::Node)]
#[node(tag = "replacement event", custom_display)]
pub enum ReplacementEffect {
    Etb(etb::EtbReplacementEffect),
}

impl ReplacementEffect {
    /// Called by the derived [`Node::display`].
    fn display_node(&self, out: &mut crate::TreeFormatter<'_>) -> std::io::Result<()> {
        use std::io::Write;
        write!(out, "replacement effect:")?;
        out.push_inter_branch()?;
        match self {
            Self::Etb(child) => child.display(out)?,
        }
        out.pop_branch();
        Ok(())
    }
}

impl Default for ReplacementEffect {
    fn default() -> Self {
        Self::Etb(Default::default())
    }
}
