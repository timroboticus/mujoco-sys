use std::ffi::CStr;
use std::ptr::NonNull;

use crate::{sys, text};

/// A compiled world, `mjModel`.
pub struct Model(NonNull<sys::mjModel>);

// SAFETY: it owns its memory, and MuJoCo changes a model only through a mutable pointer.
unsafe impl Send for Model {}
unsafe impl Sync for Model {}

impl Model {
    /// # Safety
    /// `model` is a valid model that nothing else owns.
    pub unsafe fn from_raw(model: NonNull<sys::mjModel>) -> Self {
        Self(model)
    }

    pub fn raw(&self) -> &sys::mjModel {
        // SAFETY: valid for as long as `self`.
        unsafe { self.0.as_ref() }
    }

    /// # Safety
    /// Sizes, addresses and pointers must stay what MuJoCo made them.
    pub unsafe fn raw_mut(&mut self) -> &mut sys::mjModel {
        unsafe { self.0.as_mut() }
    }

    pub fn opt(&self) -> &sys::mjOption {
        &self.raw().opt
    }

    /// `mj_name2id`.
    pub fn name2id(&self, kind: sys::mjtObj, name: &str) -> Option<usize> {
        let name = text(name);
        // SAFETY: both pointers are valid.
        let id = unsafe { sys::mj_name2id(self.raw(), kind, name.as_ptr()) };
        usize::try_from(id).ok()
    }

    /// `mj_id2name`. `None` for things without a name too.
    pub fn id2name(&self, kind: sys::mjtObj, id: usize) -> Option<&str> {
        // SAFETY: MuJoCo checks the id; the name lives in the model.
        unsafe {
            let name = sys::mj_id2name(self.raw(), kind, i32::try_from(id).ok()?);
            (!name.is_null()).then(|| CStr::from_ptr(name).to_str().ok())?
        }
    }
}

impl Clone for Model {
    fn clone(&self) -> Self {
        // SAFETY: copies a valid model into new memory.
        let copy = unsafe { sys::mj_copyModel(std::ptr::null_mut(), self.raw()) };
        Self(NonNull::new(copy).expect("memory for a model"))
    }
}

impl Drop for Model {
    fn drop(&mut self) {
        // SAFETY: owned, and not used again.
        unsafe { sys::mj_deleteModel(self.0.as_ptr()) }
    }
}
