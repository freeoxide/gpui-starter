# gpui-starter-simple

The minimal example. Builds the root `gpui-starter` library with default
features disabled and runs the same bootstrap as the root binary.

This is a separate workspace, so building it does not unify features with
the root workspace.

## Run

```sh
cd demo/simple
cargo run
```

Or from the repository root:

```sh
cargo run --manifest-path demo/simple/Cargo.toml
```
