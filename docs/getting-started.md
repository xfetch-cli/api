# Getting Started

<p>
  This repository hosts seven public crates: <code>xfetch-api-common</code>
  (shared protocol/IO/timeout primitives), <code>xfetch-plugin-api</code>
  (plugins), <code>xfetch-extension-api</code> (extensions),
  <code>xfetch-effect-api</code> (effects), <code>xfetch-command-api</code>
  (CLI commands), <code>xfetch-layer-api</code> (layers), and
  <code>xfetch-guest-api</code> (host calls for WebAssembly guests). The
  component protocol lives in <code>wit/xfetch-runtime.wit</code>. The current
  release line is <strong>0.3.3</strong>.
</p>

<h2>Git Dependency</h2>

<pre><code class="language-toml">[dependencies]
serde = { version = "1", features = ["derive"] }
xfetch-plugin-api = { git = "https://github.com/xfetch-cli/api", package = "xfetch-plugin-api" }
xfetch-api-common = { git = "https://github.com/xfetch-cli/api", package = "xfetch-api-common" }
xfetch-extension-api = { git = "https://github.com/xfetch-cli/api", package = "xfetch-extension-api" }
xfetch-effect-api = { git = "https://github.com/xfetch-cli/api", package = "xfetch-effect-api" }
xfetch-command-api = { git = "https://github.com/xfetch-cli/api", package = "xfetch-command-api" }
xfetch-layer-api = { git = "https://github.com/xfetch-cli/api", package = "xfetch-layer-api" }
</code></pre>

<h2>Local Development</h2>

<p>
  During multi-repo development, you can use a standard Cargo
  <code>path</code> dependency instead.
</p>

<pre><code class="language-toml">[dependencies]
serde = { version = "1", features = ["derive"] }
xfetch-plugin-api = { path = "../api/crates/plugin-api" }
xfetch-extension-api = { path = "../api/crates/extension-api" }
xfetch-effect-api = { path = "../api/crates/effect-api" }
xfetch-command-api = { path = "../api/crates/command-api" }
xfetch-layer-api = { path = "../api/crates/layer-api" }
</code></pre>

<h2>Runtime Model</h2>

<p>
  Plugins, extensions, effects, commands and layers are standalone
  executables. The core writes one JSON request to <code>stdin</code>, the
  program reads it, and writes one response to <code>stdout</code> (JSON for
  plugins, extensions, effects and layers; plain text for commands).
</p>

<p>
  The same contract applies to WebAssembly core modules
  (<code>wasm32-wasip1</code>). Components export <code>run</code> from the
  WIT world instead. See
  <a href="./wasm-guests.md">WebAssembly Guests</a> to build in Rust, Python,
  Go or C, with manifest-based capabilities and sandbox limits.
</p>

<h2>Next Step</h2>

<ul>
  <li>See <a href="./plugin-sdk.md">Plugin SDK</a> for the plugin API.</li>
  <li>See <a href="./extension-sdk.md">Extension SDK</a> for the extension API.</li>
  <li>See <a href="./effect-sdk.md">Effect SDK</a> for the effect API.</li>
  <li>See <a href="./command-sdk.md">Command SDK</a> for CLI command addons.</li>
  <li>See <a href="./layer-sdk.md">Layer SDK</a> for top-level layer features.</li>
  <li>See <a href="./protocol.md">Protocol Reference</a> for the wire formats.</li>
  <li>See <a href="./examples.md">Examples</a> for minimal implementations.</li>
</ul>
