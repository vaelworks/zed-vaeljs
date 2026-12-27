# VaelJS (`vjs`) for Zed

Language support and LSP integration for VaelJS (`.vts`, `.vjs`) in [Zed](https://zed.dev).

## Contents

- `extension.toml` — Zed extension manifest (`languages = ["languages/vaeljs", "languages/vaeljs-js"]`, per upstream `ExtensionManifest`) registering the `VaelJS TypeScript` (`.vts`) and `VaelJS JavaScript` (`.vjs`) languages and the `vaeljs-lsp` language server.
- `languages/vaeljs/config.toml` — `VaelJS TypeScript` configuration (upstream `LanguageConfig`): `vts` path suffix, `^#!.*\bvjs(?:-lite)?\b` first-line (shebang) pattern, `// ` line comments, `block_comment = { start = "/*", prefix = "* ", end = "*/", tab_size = 1 }`, `brackets` with `close`/`newline`/`not_in`, and `autoclose_before = ";:.,=}])>"`.
- `languages/vaeljs-js/config.toml` — `VaelJS JavaScript` configuration: same `LanguageConfig` shape for `vjs` files.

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

`vjs lsp` is wired via `~/.config/zed/settings.json` — no WASM adapter is needed when it is configured in settings (the `binary.path`/`arguments` below point Zed directly at the local `vjs` executable). Add the `vaeljs-lsp` language server to your Zed `settings.json` (keybinding: `cmd+,` / gear icon → Open Settings, or edit `~/.config/zed/settings.json`):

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
