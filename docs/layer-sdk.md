# Layer SDK

<p>
  <code>xfetch-layer-api</code> is the contract for layers: complete,
  installable features that can add top-level commands and transform how
  xfetch fetches and renders information. Layers are invoked directly as
  <code>xfetch &lt;layer&gt; [args...]</code>, without the <code>run</code>
  prefix used by command addons.
</p>

<h2>Protocol</h2>

<ul>
  <li>Request: one JSON object on stdin for every operation.</li>
  <li>Response: one JSON object on stdout for every operation.</li>
  <li>Diagnostics: stderr only.</li>
  <li>Version: <code>1</code>; kind: <code>"layer"</code>.</li>
  <li>Admin: <code>operation: "describe"</code> returns layer metadata.</li>
</ul>

<pre><code class="language-json">{
  "version": 1,
  "kind": "layer",
  "layer": "demo",
  "operation": "command",
  "command": "demo",
  "argv": ["hello"],
  "cwd": "/home/user/project",
  "env": {},
  "args": null,
  "config": null,
  "lines": null,
  "admin": null
}</code></pre>

<pre><code class="language-json">{
  "exit_code": 0,
  "stdout": "hello\n",
  "stderr": "",
  "render": false,
  "config": null,
  "lines": null
}</code></pre>

<h2>Operations</h2>

<ul>
  <li><code>command</code>: run a top-level command. The core prints <code>stdout</code>, forwards <code>stderr</code>, exits with <code>exit_code</code>, and renders <code>stdout</code> through the configured layout and logo when <code>render</code> is true.</li>
  <li><code>describe</code>: return <code>{name, version, kind, description, usage, commands, hooks, options}</code>.</li>
  <li><code>pre_fetch</code>: receive the resolved <code>config</code> and return a replacement config in <code>config</code>. This runs before probes and rendering.</li>
  <li><code>post_render</code>: receive the rendered content <code>lines</code> and return replacement lines in <code>lines</code>. This runs before intro effects and printing.</li>
</ul>

<p>
  Hook operations are opt-in. The user enables them in
  <code>~/.config/xfetch/config.jsonc</code>:
</p>

<pre><code class="language-jsonc">"layers": [
  {
    "layer": "demo",
    "hooks": ["pre_fetch", "post_render"],
    "args": { "mode": "compact" },
    "timeout_secs": 10
  }
]</code></pre>

<p>
  A layer that is only used for commands does not need a config entry.
  Built-in xfetch subcommands always win over layer names.
</p>

<h2>Describe Response</h2>

<pre><code class="language-json">{
  "name": "demo",
  "version": "0.1.0",
  "kind": "layer",
  "description": "Demo layer",
  "usage": "xfetch demo",
  "commands": [
    { "name": "demo", "description": "Demo layer", "usage": "xfetch demo" }
  ],
  "hooks": ["pre_fetch", "post_render"],
  "options": ["mode"]
}</code></pre>

<h2>Rust Layer</h2>

<pre><code class="language-toml">[dependencies]
serde_json = "1"
xfetch-layer-api = "0.3"
xfetch-guest-api = "0.3"</code></pre>

<pre><code class="language-rust">use xfetch_layer_api::{
    read_layer_request, write_layer_response, LayerOperation, LayerResponse,
};

fn main() {
    let request = read_layer_request().expect("read request");
    let response = match request.operation {
        LayerOperation::Command =&gt; {
            LayerResponse::text(format!("hello {}\n", request.argv.join(" ")))
        }
        LayerOperation::PreFetch =&gt; {
            let mut config = request.config.unwrap_or_default();
            config["layout"] = serde_json::json!("minimal");
            LayerResponse::config(config)
        }
        LayerOperation::PostRender =&gt; LayerResponse::lines(vec![
            "rendered by the demo layer".to_string(),
        ]),
        LayerOperation::Describe =&gt; LayerResponse::default(),
    };
    write_layer_response(&amp;response).expect("write response");
}</code></pre>

<p>
  <code>read_layer_request()</code> answers <code>describe</code> requests
  automatically from the <code>admin</code> metadata. Layers that advertise
  multiple commands or hooks should use
  <code>parse_layer_request()</code> and return their own
  <code>LayerDescription</code>.
</p>

<h2>Native Layer</h2>

<p>
  Native layers receive the command arguments as process arguments and the
  JSON request on stdin. The core also sets these environment variables:
</p>

<ul>
  <li><code>XFETCH_LAYER</code>: installed layer name.</li>
  <li><code>XFETCH_LAYER_OPERATION</code>: <code>command</code>, <code>pre_fetch</code> or <code>post_render</code>.</li>
  <li><code>XFETCH_LAYER_COMMAND</code>: invoked command name (command operation).</li>
  <li><code>XFETCH_VERSION</code>: running core version.</li>
</ul>

<p>
  The same request fields are available in JSON, so a layer may rely on either
  form. Native layers run unsandboxed with the current user's privileges.
</p>

<h2>Component Guest</h2>

<p>
  Component guests implement the <code>layer</code> world in
  <code>wit/xfetch-runtime.wit</code>:
</p>

<pre><code class="language-wit">world layer {
    import host;
    export run: func(request: string) -&gt; result&lt;string, string&gt;;
}</code></pre>

<p>
  Parse the request string, use the typed <code>host.fetch</code> /
  <code>host.exec</code> imports as needed, and return the JSON response as a
  string. Wasm layers use the manifest capability policy: HTTP, exec,
  filesystem, environment and args are deny-by-default.
</p>

<h2>Security</h2>

<ul>
  <li>Commands are available as soon as the layer is installed; hooks only run when listed in the <code>layers</code> config.</li>
  <li>Global xfetch flags must come before the layer name: <code>xfetch --json demo ...</code>. Flags after the layer name belong to the layer.</li>
  <li>Native layers are trusted code. Wasm layers are sandboxed by their manifest.</li>
  <li>Hook failures are reported and skipped; they never abort the fetch.</li>
</ul>
