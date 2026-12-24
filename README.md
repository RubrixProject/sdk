<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/mark-dark.svg">
  <img src="docs/mark.svg" alt="rubrix-sdk" height="66">
</picture>

# rubrix-sdk

[![Verify](https://github.com/RubrixProject/sdk/actions/workflows/verify.yml/badge.svg)](https://github.com/RubrixProject/sdk/actions/workflows/verify.yml)

[Rubrix](https://github.com/RubrixProject/rubrix) · [Engine](https://github.com/RubrixProject/engine) · [Studio](https://github.com/RubrixProject/studio) · [Launcher](https://github.com/RubrixProject/launcher) · [SDK](https://github.com/RubrixProject/sdk) · [Contracts](https://github.com/RubrixProject/contracts) · [Games](https://github.com/RubrixProject/games)

Build a Rubrix game in Rust. Define tables for the data, mark fields for rendering or physics, and implement a tick. The public SDK and macros depend on contracts. Games can compile to WebAssembly without any engine or editor code.

```rust
use sdk::prelude::*;

#[table(replicated)]
struct Orb {
    #[field(position)]
    pos: Vec3,
    #[field(look, default = Asset::BALL)]
    shape: Asset,
}
```

[Start with a counter](samples/counter) · [Walk a level](samples/explorer) · [Add physics](samples/playground) · [Design notes](docs/design.md)

The Rust import remains `sdk`. In a prepared checkout, run `cargo doc -p sdk --no-deps` or build a sample with `cargo build -p explorer --locked --release --target wasm32-unknown-unknown`. For a distributable game use the [remapped build](https://github.com/RubrixProject/games/blob/main/make.py) and select the module in Studio. In an integrated checkout, `dev run arena --release` executes a sample headlessly. No package registry publication is required.

## Build and test independently

From an empty directory with Git, Python 3.11+, [rustup](https://rustup.rs) and a C++ toolchain, run the commands below. On Windows use the Visual Studio C++ build tools and Windows SDK.

    git clone https://github.com/RubrixProject/sdk.git
    cd sdk
    python prepare.py --check

The helper fetches pinned source dependencies beside the clone and installs the pinned Rust 1.100.0 toolchain with the Wasm target. It refuses to overwrite an existing checkout. For subsequent changes run `cargo build --locked --workspace` and `cargo test --locked --workspace`. Use `--local NAME` to opt into a local dependency or follow the [integrated guide](https://github.com/RubrixProject/rubrix/blob/main/handbook/engineering/develop.md).

Windows 11 x64 is the tested system. Game interface 0.4 and v0 formats may change. [Status and limitations](STATUS.md) · [Contributing](https://github.com/RubrixProject/.github/blob/main/CONTRIBUTING.md) · [Private security reports](https://github.com/RubrixProject/.github/blob/main/SECURITY.md) · [Licensing including MIT OR Apache-2.0](LICENSING.md)
