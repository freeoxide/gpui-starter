# Demos

Three ways to run the app, plus the relay server for the Shared Canvas page.
The app code lives in the root `gpui-starter` crate. `demo/full` and
`demo/simple` are thin wrappers and root workspace members, so a plain
`cargo build` at the root skips them.

## Root starter

The default feature set (`standard`), from the repository root:

```sh
cargo run
```

## Full showcase

The root library with the `full` feature, through `demo/full` (package
`gpui-starter-full`):

```sh
cd demo/full
cargo run
```

## Simple example

The root library with default features off, through `demo/simple` (package
`gpui-starter-simple`):

```sh
cd demo/simple
cargo run
```

## Collab server

The Shared Canvas page needs the `collab-canvas` feature, which only `full`
enables. It starts in demo mode with local peers and needs no server. Live
mode needs a native build and a running relay. Start the relay in a separate
terminal from the repository root:

```sh
cargo run -p collab-server
```

The relay binds `127.0.0.1:3001` by default. `COLLAB_HOST` and `COLLAB_PORT`
override the address. `GET /healthz` returns `ok`. The page connects to
`http://127.0.0.1:3001` by default. The relay has no authentication, so keep
it on loopback unless the network is trusted.
