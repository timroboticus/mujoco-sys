//! Raw bindings to MuJoCo's C API, made by `scripts/generate.py` from Google's headers. The `mujoco` crate is the safe
//! way in.
#![no_std]
#![allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    clippy::all
)]

include!("bindings.rs");
