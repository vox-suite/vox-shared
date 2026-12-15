# Vox Shared

Vox Shared keeps behavior and design consistent across the product. The Rust workspace shares domain types such as SMS classifications and meeting data between clients and services. It also contains `vox-db`, the Postgres helper used by [Bridge](https://github.com/vox-suite/vox-bridge), and the [theme source](theme/README.md) used across Desktop, Web, and Android.

## Get started from source

Install Rust and Cargo, then run the workspace checks from the repository root:

```sh
cargo check --locked --workspace
cargo test --locked --workspace
```

For UI work, edit [`theme/tokens.json`](theme/tokens.json) and run the generator with Node.js from a checkout alongside the Vox app repositories:

```sh
node theme/build.mjs
```

The generated light and dark tokens feed the web and desktop stylesheets and the Android Compose theme. See [the theme README](theme/README.md) for output paths and app integration. Share definitions here when they already have multiple consumers, and check the affected apps when changing a common contract.
