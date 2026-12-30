//! MuJoCo for Rust, straight on Google's C API. Names are MuJoCo's: its documentation is this crate's too.
//!
//! A [`Spec`] describes a world and compiles into a [`Model`]; [`Data`] is the state of one. Every array of the two is
//! a slice under its C name, with its length from the model. What this crate leaves out is in [`sys`].

mod arrays;
mod data;
mod model;
pub mod spec;

use std::ffi::{CStr, CString};

pub use arrays::MODEL_ARRAYS;
pub use data::Data;
pub use model::Model;
pub use mujoco_sys as sys;
pub use spec::Spec;

/// Of the MuJoCo that is linked, such as 4.2.0.
pub fn version() -> &'static str {
    // SAFETY: a constant string.
    let version = unsafe { CStr::from_ptr(sys::mj_versionString()) };
    version.to_str().expect("a version is ASCII")
}

fn text(s: &str) -> CString {
    CString::new(s).expect("a name without a zero byte")
}

/// # Safety
/// `at` is null or holds `n` values.
unsafe fn slice<'a, T>(at: *const T, n: usize) -> &'a [T] {
    if at.is_null() || n == 0 {
        return &[];
    }
    unsafe { std::slice::from_raw_parts(at, n) }
}

/// # Safety
/// `at` is null or holds `n` values that nothing else refers to.
unsafe fn slice_mut<'a, T>(at: *mut T, n: usize) -> &'a mut [T] {
    if at.is_null() || n == 0 {
        return &mut [];
    }
    unsafe { std::slice::from_raw_parts_mut(at, n) }
}
