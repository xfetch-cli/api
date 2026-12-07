//! Shared plugin protocol, validation, and entrypoint helpers for xfetch.

#![forbid(unsafe_code)]

pub mod entrypoints;
pub mod error;
pub mod io;
pub mod protocol;
pub mod timeout;

pub use entrypoints::{
    InfoPluginInput, read_info_plugin_args_or_default, read_info_plugin_request,
    read_logo_animation_request, write_info_lines, write_logo_animation_frames,
};
pub use error::{PluginApiError, Result};
pub use io::{
    parse_json_slice, parse_json_str, read_json_from_stdin, to_json_vec, write_json_to_stdout,
};
pub use protocol::{
    AdminInfo, AnimationFrame, EmptyArgs, InfoPluginRequest, InfoPluginResponse,
    KIND_INFO_PROVIDER, KIND_LOGO_ANIMATION, LogoAnimationArgs, LogoAnimationRequest,
    LogoAnimationResponse, PROTOCOL_VERSION, PluginDescription, PluginKind, PluginOperation,
};
pub use timeout::{TimedOut, with_timeout};

/// Writes a plugin description to stdout.
pub fn write_plugin_description(description: &PluginDescription) -> Result<()> {
    crate::io::write_json_to_stdout(description)
}

/// Answers a `describe` request using the addon's Cargo metadata.
#[macro_export]
macro_rules! describe_if_requested {
    ($request:expr, $kind:expr) => {
        if $request.operation == $crate::PluginOperation::Describe {
            let description = $crate::PluginDescription::new(
                env!("CARGO_PKG_NAME"),
                env!("CARGO_PKG_VERSION"),
                $kind,
                env!("CARGO_PKG_DESCRIPTION"),
            );
            if let Err(err) = $crate::write_plugin_description(&description) {
                eprintln!("{}", err);
                std::process::exit(1);
            }
            return;
        }
    };
}
