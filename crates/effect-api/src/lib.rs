//! Shared effect protocol, validation, and entrypoint helpers for xfetch.
//!
//! Effects are installable intro animations: the core renders the info lines,
//! sends them to an effect plugin, and the plugin returns a sequence of frames
//! (each a delay plus the transformed lines) that the core plays before
//! settling on the final content.

#![forbid(unsafe_code)]

pub mod entrypoints;
pub mod error;
pub mod io;
pub mod protocol;
pub mod timeout;

pub use entrypoints::{read_effect_request, write_effect_frames};
pub use error::{EffectApiError, Result};
pub use io::{
    parse_json_slice, parse_json_str, read_json_from_stdin, to_json_vec, write_json_to_stdout,
};
pub use protocol::{
    AdminInfo, EffectArgs, EffectDescription, EffectFrame, EffectKind, EffectOperation,
    EffectRequest, EffectResponse, KIND_EFFECT, PROTOCOL_VERSION,
};
pub use timeout::{TimedOut, with_timeout};

/// Writes an effect description to stdout.
pub fn write_effect_description(description: &EffectDescription) -> Result<()> {
    crate::io::write_json_to_stdout(description)
}

/// Answers a `describe` request using the addon's Cargo metadata.
#[macro_export]
macro_rules! describe_if_requested {
    ($request:expr, $kind:expr) => {
        if $request.operation == $crate::EffectOperation::Describe {
            let description = $crate::EffectDescription::new(
                env!("CARGO_PKG_NAME"),
                env!("CARGO_PKG_VERSION"),
                $kind,
                env!("CARGO_PKG_DESCRIPTION"),
            );
            if let Err(err) = $crate::write_effect_description(&description) {
                eprintln!("{}", err);
                std::process::exit(1);
            }
            return;
        }
    };
}
