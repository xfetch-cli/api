//! Minimal layer: print its arguments, or pass the config through unchanged.

use xfetch_layer_api::{LayerOperation, LayerResponse, read_layer_request, write_layer_response};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let request = read_layer_request()?;
    let response = match request.operation {
        LayerOperation::Command => {
            LayerResponse::text(format!("hello {}\n", request.argv.join(" ")))
        }
        LayerOperation::PreFetch => LayerResponse::config(request.config.unwrap_or_default()),
        LayerOperation::PostRender => LayerResponse::lines(request.lines.unwrap_or_default()),
        LayerOperation::Describe => LayerResponse::default(),
    };
    write_layer_response(&response)?;
    Ok(())
}
