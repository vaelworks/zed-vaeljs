# VaelJS (`vjs`) for Zed

Language support and LSP integration for VaelJS (`.vts`, `.vjs`) in [Zed](https://zed.dev).

## Contents

- `extension.toml` — Zed extension manifest (`languages = ["languages/vaeljs", "languages/vaeljs-js"]`, per upstream `ExtensionManifest`) registering the `VaelJS TypeScript` (`.vts`) and `VaelJS JavaScript` (`.vjs`) languages and the `vaeljs-lsp` language server.
- `languages/vaeljs/config.toml` — `VaelJS TypeScript` configuration (upstream `LanguageConfig`): `vts` path suffix, `^#!.*\bvjs(?:-lite)?\b` first-line (shebang) pattern, `// ` line comments, `block_comment = { start = "/*", prefix = "* ", end = "*/", tab_size = 1 }`, `brackets` with `close`/`newline`/`not_in`, and `autoclose_before = ";:.,=}])>"`.
- `languages/vaeljs-js/config.toml` — `VaelJS JavaScript` configuration: same `LanguageConfig` shape for `vjs` files.
- `Cargo.toml` / `Cargo.lock` / `src/lib.rs` — the Rust/Wasm extension crate (`zed-vaeljs`, `crate-type = ["cdylib"]`, dependency on `zed_extension_api`) required by the Zed extension registry. `VaelJsExtension::language_server_command` resolves `vjs` via `worktree.which("vjs")` (falling back to `vjs-lite`) and starts it with `args = ["lsp"]`, returning a clear error when neither binary is on `PATH`. `Cargo.lock` is committed, as the registry build requires it.

## No custom grammar fork

`.vts` and `.vjs` files are standard TypeScript and JavaScript, so this extension deliberately does **not** ship a `[grammars.*]` section. Instead each language reuses Zed's built-in tree-sitter grammars: `grammar = "typescript"` for `.vts` and `grammar = "javascript"` for `.vjs`. Highlighting, folding, and bracket matching therefore behave exactly like upstream TypeScript/JavaScript in Zed, with no fork to maintain. In other words, Zed's built-in `typescript`/`javascript` grammars are reused as-is; this extension only adds the `.vts`/`.vjs` language configs on top.

## Prerequisites

Install `vjs` so it is available on your `PATH` (see <https://vaeljs.com>), then verify `vjs lsp` starts.

## Install the dev extension

From Zed, open the extension developer workflow and add this directory as a dev extension, or clone/copy it into Zed's dev-extensions directory:

```sh
mkdir -p ~/.local/share/zed/extensions/dev
ln -s "$PWD" ~/.local/share/zed/extensions/dev/vaeljs
```

Then run `zed: install dev extension` (via the command palette / Extensions panel → "Install Dev Extension") and select this directory. Restart Zed and open a `.vts` or `.vjs` file to verify highlighting.

## Wire up `vjs lsp` in Zed settings

When this extension is installed from the Zed extension registry, the Rust/Wasm crate in `src/lib.rs` resolves the server automatically: it looks up `vjs` on `PATH` (falling back to `vjs-lite`) and runs it with the `lsp` argument. As a manual alternative (or to pin a specific binary), `vjs lsp` can also be wired via `~/.config/zed/settings.json` — the `binary.path`/`arguments` below point Zed directly at the local `vjs` executable, bypassing the Wasm adapter. Add the `vaeljs-lsp` language server to your Zed `settings.json` (keybinding: `cmd+,` / gear icon → Open Settings, or edit `~/.config/zed/settings.json`):

```json
{
  "lsp": {
    "vaeljs-lsp": {
      "binary": {
        "path": "vjs",
        "arguments": ["lsp"]
      }
    }
  },
  "languages": {
    "VaelJS TypeScript": {
      "language_servers": ["vaeljs-lsp"]
    },
    "VaelJS JavaScript": {
      "language_servers": ["vaeljs-lsp"]
    }
  }
}
```

If your Zed version uses the older `language_servers` settings shape, use the equivalent form:

```json
{
  "language_servers": {
    "vaeljs-lsp": {
      "command": "vjs",
      "args": ["lsp"]
    }
  }
}
```

Either way the server started is always `vjs lsp`, providing diagnostics, completion, hover, and document symbols for `.vts`/`.vjs` files. The server is also registered for plain `TypeScript` and `JavaScript` languages (see `languages` in `extension.toml`), so `.ts`/`.js` files inside a VaelJS project (with a `vael.jsonc`/`vael.json` manifest) get the same server.

## Submitting to the Zed extension registry

This repository is ready for submission to [`zed-industries/extensions`](https://github.com/zed-industries/extensions): it ships `extension.toml`, the `languages/` configs, and the Rust/Wasm crate (`Cargo.toml`, `Cargo.lock`, `src/lib.rs`) the registry build expects.

To submit, in a fork/clone of `zed-industries/extensions`:

1. Add a git submodule for this repository:

   ```sh
   git submodule add https://github.com/vaelworks/zed-vaeljs.git extensions/vaeljs
   ```

2. Add an entry for it in `extensions.toml` at the root of that repository:

   ```toml
   [vaeljs]
   submodule = "extensions/vaeljs"
   version = "0.1.0"
   ```

   (`version` must match the `version` in this repository's `extension.toml`; the submodule must point at a commit of this repository.)

3. Open a pull request against `zed-industries/extensions` adding the submodule and the `extensions.toml` entry. See <https://zed.dev/docs/extensions/publishing/overview> for the publishing guidelines.

Verify the Wasm crate builds cleanly before submitting (install the target once with `rustup target add wasm32-wasip1`):

```sh
cargo build --release --target wasm32-wasip1
cargo test
```
