use crate::error::Result;
use crate::io::{read_json_from_stdin, write_json_to_stdout};
use crate::protocol::{EffectFrame, EffectRequest, EffectResponse};
use crate::write_effect_description;

/// Reads and validates an `EffectRequest` from stdin. The standard entrypoint
/// for effect binaries.
pub fn read_effect_request() -> Result<EffectRequest> {
    let request: EffectRequest = read_json_from_stdin()?;
    request.validate()?;
    if request.operation == crate::EffectOperation::Describe {
        write_effect_description(&crate::EffectDescription::new(
            request
                .admin
                .as_ref()
                .map(|a| a.name.as_str())
                .unwrap_or_default(),
            request
                .admin
                .as_ref()
                .map(|a| a.version.as_str())
                .unwrap_or_default(),
            request.kind.clone(),
            request
                .admin
                .as_ref()
                .map(|a| a.description.as_str())
                .unwrap_or_default(),
        ))?;
        std::process::exit(0);
    }
    Ok(request)
}

/// Validates and writes the effect frames to stdout. The standard exit for
/// effect binaries.
pub fn write_effect_frames(frames: Vec<EffectFrame>) -> Result<()> {
    let response = EffectResponse::new(frames);
    response.validate()?;
    write_json_to_stdout(&response)
}
