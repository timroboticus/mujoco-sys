# mujoco-sys (Rust module)

Bindings to MuJoCo's C API: the only place that talks to C. The engine uses the `mujoco` crate; nothing else needs it.

This module follows the root `CLAUDE.md` (outside-in rule, conventions). Rules here add to it.

## Commands

- `go-task check` — must pass before every commit (fmt, clippy `-D warnings`, tests).
- `scripts/generate.py` — the generated files again (needs clang and bindgen); CI fails if they differ.
- `scripts/build-library.sh VERSION TARGET OUT` — the static library, as the `library` workflow builds it.

## Rules

- The public API is what `README.md` documents. Update it in the same change as the code.
- Names and meanings are the C API's. Nothing robot-, Bevy- or axis-specific: that is the engine's.
- `sys/src/bindings.rs`, `mujoco/src/arrays.rs` and `mujoco/src/spec/setters.rs` are generated: change `scripts/generate.py`.
- Sources are Google's headers and documentation only. Copy nothing from other bindings.
- MuJoCo's version is in one place, `sys/Cargo.toml`.
