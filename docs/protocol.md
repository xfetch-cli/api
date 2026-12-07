# Protocol Reference

<p>
  The current wire protocol version is <code>1</code>.
</p>

<h2>Plugin Kinds</h2>

<ul>
  <li><code>logo_animation</code></li>
  <li><code>info_provider</code></li>
  <li><code>effect</code></li>
  <li><code>config_provider</code> (extension protocol)</li>
  <li><code>command</code> (CLI command protocol; plain-text response)</li>
  <li><code>layer</code> (top-level commands and fetch hooks; JSON response)</li>
</ul>

<h2>Logo Animation Request</h2>

<pre><code class="language-json">{
  "version": 1,
  "kind": "logo_animation",
  "lines": ["line 1", "line 2"],
  "frames": [["frame 1"], ["frame 2"]],
  "args": {
    "fps": 12,
    "duration_ms": 1200,
    "loop": true,
    "style": "wave"
  }
}</code></pre>

<h2>Logo Animation Response</h2>

<pre><code class="language-json">{
  "frames": [
    {
      "delay_ms": 80,
      "lines": ["rendered line 1", "rendered line 2"]
    }
  ]
}</code></pre>

<h2>Admin Describe</h2>

<p>
  Plugin, effect, command and layer requests accept an optional
  <code>operation</code> field. <code>apply</code> is the default; the core uses
  <code>describe</code> to read administration metadata without changing the
  fetch. The <code>admin</code> object is supplied by the core from the
  installed addon metadata.
</p>

<pre><code class="language-json">{
  "version": 1,
  "kind": "info_provider",
  "operation": "describe",
  "admin": {
    "name": "xfetch-plugin-weather",
    "version": "0.2.0",
    "description": "Weather information"
  },
  "args": null
}</code></pre>

<pre><code class="language-json">{
  "name": "xfetch-plugin-weather",
  "version": "0.2.0",
  "kind": "info_provider",
  "description": "Weather information",
  "options": ["format"]
}</code></pre>

<p>
  The same request shape works for <code>logo_animation</code>,
  <code>effect</code>, <code>command</code> and <code>layer</code> kinds.
  Effect and plugin responses may add <code>options</code>; command and layer
  descriptions also expose <code>usage</code>. Omitting
  <code>operation</code> keeps the historical behavior.
</p>

<h2>Info Provider Request</h2>

<pre><code class="language-json">{
  "version": 1,
  "kind": "info_provider",
  "args": {
    "username": "example",
    "max_lines": 5
  }
}</code></pre>

<h2>Info Provider Response</h2>

<pre><code class="language-json">{
  "lines": [
    "line one",
    "line two"
  ]
}</code></pre>

<h2>Effect Request</h2>

<p>
  The core renders the info lines and sends them to an effect binary
  (<code>xfetch-effect-&lt;name&gt;</code>); the effect returns per-frame states.
</p>

<pre><code class="language-json">{
  "version": 1,
  "kind": "effect",
  "lines": ["\u001b[32m os: Arch \u001b[0m", "\u001b[32m cpu: 3.2 GHz \u001b[0m"],
  "args": {
    "style": "glitch",
    "duration_ms": 800,
    "fps": 30
  }
}</code></pre>

<h2>Effect Response</h2>

<pre><code class="language-json">{
  "frames": [
    { "delay_ms": 33, "lines": ["@peo@f8i*xo&23#", "1qnx4w9@&k6c"] },
    { "delay_ms": 33, "lines": ["os: Arch", "cpu: 3.2 GHz"] }
  ]
}</code></pre>

<p>
  The last frame should reach the final content. Effects must keep ANSI escape
  sequences intact while transforming the lines.
</p>

<h2>Config Provider Request (Extension)</h2>

<pre><code class="language-json">{
  "version": 1,
  "kind": "config_provider",
  "config": { "show_colors": true, "modules": ["os", "cpu"] },
  "args": { "strategy": "random" },
  "operation": "apply",
  "resource": null
}</code></pre>

<p>
  <code>operation</code> defaults to <code>apply</code> and
  <code>resource</code> is optional. <code>describe</code> asks the extension
  for its editable resources without changing the config. Backward-compatible:
  old requests omit both fields.
</p>

<h2>Config Provider Response (Extension)</h2>

<pre><code class="language-json">{
  "config": { "show_colors": false, "modules": ["cpu", "memory"] },
  "resources": []
}</code></pre>

<pre><code class="language-json">{
  "config": null,
  "resources": [
    {
      "id": "tree-view",
      "name": "Tree view",
      "path": "~/.config/xfetch/fetchs/tree/config.jsonc",
      "kind": "jsonc",
      "writable": true,
      "metadata": { "strategy": "daily" }
    }
  ]
}</code></pre>

<p>
  <code>resources</code> is optional and normally only present for
  <code>describe</code>; old responses with only <code>config</code> remain
  valid. TUI clients use <code>apply</code> plus a <code>resource</code> id to
  preview/edit a specific sub-config.
</p>

<h2>Command Request</h2>

<p>
  Command addons receive positional arguments and return plain text lines. The
  request is JSON; the response is not.
</p>

<pre><code class="language-json">{
  "version": 1,
  "kind": "command",
  "command": "github",
  "args": ["owner/repo"],
  "cwd": "/home/user/project",
  "env": {}
}</code></pre>

<h2>Command Response</h2>

<pre><code class="language-text">repo: owner/repo
author: owner
languages: C, JavaScript, PHP
stars: 1234
</code></pre>

<p>
  The core prints the response as-is unless a layout is requested. Lines are
  separated by <code>\n</code>; stderr is reserved for diagnostics.
</p>

<h2>Layer Request</h2>

<p>
  Layers are invoked directly as <code>xfetch &lt;layer&gt; [argv...]</code>.
  They also receive <code>pre_fetch</code> and <code>post_render</code>
  operations when the user enables them in the <code>layers</code> config
  list. Every layer operation uses a JSON response.
</p>

<pre><code class="language-json">{
  "version": 1,
  "kind": "layer",
  "layer": "demo",
  "operation": "pre_fetch",
  "command": "",
  "argv": [],
  "cwd": "/home/user/project",
  "env": {},
  "args": { "mode": "compact" },
  "config": { "layout": "section", "modules": ["os", "kernel"] },
  "lines": null,
  "admin": null
}</code></pre>

<h2>Layer Response</h2>

<pre><code class="language-json">{
  "exit_code": 0,
  "stdout": "",
  "stderr": "",
  "render": false,
  "config": { "layout": "minimal", "modules": ["os"] },
  "lines": null
}</code></pre>

<p>
  <code>pre_fetch</code> returns a replacement <code>config</code>;
  <code>post_render</code> returns replacement <code>lines</code>. Command
  responses use <code>stdout</code>, <code>stderr</code>,
  <code>exit_code</code> and <code>render</code>. Hook failures are reported
  and skipped, so a broken layer cannot abort the fetch.
</p>

<h2>WebAssembly Guests</h2>

<p>
  WebAssembly core modules use this same protocol unchanged: the request is
  written to WASI stdin and the response read from stdout. Additionally they
  may call the host bridge documented in
  <code>xfetch/docs/WASM.md</code>:
</p>

<ul>
  <li><code>http</code>: <code>{ method, url, headers, body_base64?, timeout_ms? }</code> &rarr; <code>{ status, headers, body_base64 }</code>.</li>
  <li><code>exec</code>: <code>{ program, args, stdin_base64?, env?, timeout_ms? }</code> &rarr; <code>{ code, stdout_base64, stderr_base64 }</code>.</li>
  <li><code>log</code>: <code>{ level, message }</code>.</li>
  <li><code>version</code>: <code>{ runtime, protocol, xfetch, guest_kind }</code>.</li>
</ul>

<p>
  Responses are wrapped as <code>{"ok":true,"value":...}</code> or
  <code>{"ok":false,"error":{"kind","message"}}</code>. Component guests
  bypass JSON host calls and use the typed interface defined in
  <a href="../wit/xfetch-runtime.wit"><code>wit/xfetch-runtime.wit</code></a>.
</p>

<h2>Compatibility</h2>

<p>
  Protocol changes should be introduced in this repository first and then
  adopted by the core and official plugin repositories together.
</p>
