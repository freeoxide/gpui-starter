# gpui-starter-full

The all-features showcase. Builds the root `gpui-starter` library with its
`full` feature enabled and runs the same bootstrap as the root binary.

This is a separate workspace, so building it does not unify features with
the root workspace.

## Run

```sh
cd demo/full
cargo run
```

Or from the repository root:

```sh
cargo run --manifest-path demo/full/Cargo.toml
```
