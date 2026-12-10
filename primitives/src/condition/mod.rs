#![allow(missing_docs)]

pub mod signal;
pub mod status;

pub use signal::{self_emitted_signal, self_received_signal};
pub use status::{is_checked, is_loading, on_error, on_success};
