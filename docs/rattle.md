# Rattle toolchain notes

The generator is intended to use [Anthropic's Rattle](https://github.com/anthropics/rattle), with the initial implementation written in its Rust dialect. The Rattle project currently describes itself as a research preview and documents an x86-64 Linux target. This repository's authoring environment may not match that target; check the official setup guide before attempting a build.

Rattle source uses `.rt` for contracts and `.rs` for code without contracts. The official project uses Bazel crate rules. This repository keeps the core logic under `rattle/src/`; compiler integration and Git-process execution are an active milestone. Until that work is complete, the checked-in Rattle core is not advertised as a working full history generator.

Rattle is not maintained as a production tool and its upstream README warns against production use. This is an educational prototype, not a security-sensitive application.
