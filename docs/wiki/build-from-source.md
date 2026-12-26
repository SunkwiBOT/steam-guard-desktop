# Build from source

```bash
npm ci
npm run dev:app     # application, interface hot reloaded
npm run build:app   # release executable with the interface embedded
```

You need Rust 1.94 or newer, Node 22.18 or newer (24.11 or newer for Node 24), and the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system. `rustup` installs
the Rust version pinned in `rust-toolchain.toml` on its own.

What the app shares with Steam Account Switcher is in
[steam-kit](https://github.com/SunkwiBOT/steam-kit): `npm` and `cargo` fetch the version named in
`package.json` and `Cargo.toml`.

## Server

```bash
npm run build                                     # the interface, embedded in the server
HOST=127.0.0.1 SGD_PASSWORD="<12 characters or more>" cargo run -p guard-server
```

Build the interface first: without `ui/dist`, the server does not compile. Without `HOST`, the server
answers on every network address of the computer, in plain HTTP. It listens on port 8080 and keeps its
data in `data/`; `PORT` and `DATA_DIR` change them. `docker build .` makes the image.

## Translations

- The interface has one catalogue per language in `messages/`; `en.json` is the reference, and
  `project.inlang/settings.json` lists the languages. Add a new key to every catalogue, with the same
  variables and the plural forms the language needs.
- Write whole sentences: never build one from translated pieces.
- The tray and native dialogs use the same catalogues, built into the executable by `src-tauri/build.rs`.
- Errors cross from Rust as codes (`guard-core/src/error_code.rs`), translated in
  `ui/src/shared/utils/errors.utils.ts`.
