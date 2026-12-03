# Extension SDK

<p>
  <code>xfetch-extension-api</code> provides the public types that extension
  authors are expected to use. Extensions are standalone binaries that
  communicate with xfetch over a stdin/stdout JSON protocol, separate from the
  plugin system.
</p>

<p>
  WebAssembly guests share this same protocol and SDK types; see
  <a href="./wasm-guests.md">WebAssembly Guests</a> for the manifest, host
  calls and per-language builds.
</p>

<h2>Core Types</h2>

<ul>
  <li><code>ConfigProviderRequest</code></li>
  <li><code>ConfigProviderResponse</code></li>
  <li><code>ProviderOperation</code> and <code>ProviderResource</code></li>
  <li><code>ExtensionKind</code></li>
  <li><code>ExtensionApiError</code></li>
</ul>

<h2>Entrypoints and Helpers</h2>

<ul>
  <li><code>read_config_provider_request()</code>: read and validate stdin.</li>
  <li><code>read_config_provider_args_or_default::&lt;T&gt;()</code>: read the request and parse typed args.</li>
  <li><code>write_config_provider_response(&amp;response)</code>: write stdout.</li>
  <li><code>write_config(value)</code>: convenience wrapper for returning a config.</li>
  <li><code>ConfigProviderRequest::validate()</code>, <code>kind_enum()</code>, <code>parse_args::&lt;T&gt;()</code> and <code>parse_args_or_default::&lt;T&gt;()</code>.</li>
  <li><code>ConfigProviderResponse::with_resources()</code> and
  <code>ProviderResource::new()</code> for editable sub-config discovery.</li>
  <li><code>io</code> helpers: <code>parse_json_str</code>, <code>parse_json_slice</code>, <code>to_json_vec</code>, <code>read_json_from_stdin</code>, <code>write_json_to_stdout</code>.</li>
</ul>

<h2>Runtime Model</h2>

<p>
  xfetch writes one <code>ConfigProviderRequest</code> JSON to <code>stdin</code>
  (the fully resolved config plus optional <code>args</code>), the extension
  modifies it, and writes one <code>ConfigProviderResponse</code> JSON to
  <code>stdout</code> with the new config.
</p>

<pre><code class="language-json">{
  "version": 1,
  "kind": "config_provider",
  "config": { "show_colors": true, "modules": ["os", "cpu"] },
  "args": { "strategy": "random" }
}</code></pre>

<h2>Response</h2>

<pre><code class="language-json">{
  "config": { "show_colors": false, "modules": ["cpu", "memory"] }
}</code></pre>

<h2>Error Handling</h2>

<p>
  Extensions should write errors to <code>stderr</code> and exit with a
  non-zero code; the core skips the extension and keeps the previous config.
</p>

<h2>Design Notes</h2>

<ul>
  <li>The crate owns the shared wire protocol, not end-user config files.</li>
  <li>Extensions run at config load time and can modify or replace the effective config.</li>
  <li>Official extensions are expected to use the same public SDK as third-party extensions.</li>
</ul>
