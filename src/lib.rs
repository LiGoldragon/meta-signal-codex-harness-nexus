//! The Codex Harness Nexus's meta vocabulary: its configuration, set one
//! value at a time, and the subscription that follows its readout. The text
//! budget is the translator's own setting, which the translator answers
//! itself; every other setting is the Nexus's. The readout is the recorded
//! configuration, the hooks to install into Codex's homes and where they are
//! installed from, the sessions directories recorded but not yet present,
//! which the Nexus awaits, and how the hooks were last installed in each
//! home; a directory present that cannot be watched is refused, never
//! recorded.

mod generated {
    pub mod signal;
}
mod following;

pub use generated::signal::*;
