# Demos

Three ways to run the app, plus the collaboration relay server used by the
Shared Canvas page. The app code lives once in the root `gpui-starter` crate;
`demo/full` and `demo/simple` are thin wrappers with their own workspaces.

## Root starter

The default build from the repository root:

```sh
cargo run
```

## Full showcase

All features enabled, via the separate `demo/full` workspace
(`gpui-starter-full`):

```sh
cd demo/full
cargo run
```

## Simple example

The root library with default features disabled, via the separate
`demo/simple` workspace (`gpui-starter-simple`):

```sh
cd demo/simple
cargo run
```

## Collab server

The Shared Canvas page (`demo/collab-protocol` wire types,
`demo/collab-server` socket.io relay) can run in demo mode with no server.
For live sync between clients, start the relay in a separate terminal:

```sh
cargo run -p collab-server
```

Run that command from the repository root. The server is a root workspace
member and binds `127.0.0.1:3001` by default (`COLLAB_HOST` and
`COLLAB_PORT` override the address) and answers `GET /healthz` with `ok`.
Leave it on loopback unless the network is trusted: it has no
authentication.
