# xfetch-layer-api

Shared types and IO helpers for xfetch layers.

A layer is a standalone executable that can provide top-level commands
(`xfetch <layer> ...`) and, when explicitly enabled in the `layers` config
list, transform the fetch pipeline (`pre_fetch` and `post_render`).

Every operation uses one JSON request on stdin and one JSON response on
stdout. Native layers also receive the command arguments as process
arguments.

```rust
use xfetch_layer_api::{read_layer_request, write_layer_response, LayerResponse};

fn main() {
    let request = read_layer_request().expect("read request");
    let output = match request.operation {
        xfetch_layer_api::LayerOperation::Command => {
            LayerResponse::text(format!("hello {}\n", request.argv.join(" ")))
        }
        _ => LayerResponse::default(),
    };
    write_layer_response(&output).expect("write response");
}
```

Component guests use the `layer` world in `wit/xfetch-runtime.wit` and return
the same JSON response from `run`. See `docs/layer-sdk.md` for the complete
contract and `examples/simple-layer.rs` for a runnable example.
