//! Describing a world, `mjSpec`. Every part has a setter per field of its C struct, under the field's name (`kind` for
//! `type`); kinds are the constants in [`sys`](crate::sys).
//!
//! ```
//! use mujoco::{Spec, sys};
//!
//! let mut spec = Spec::new();
//! let mut world = spec.world();
//! let mut ball = world.add_body().name("ball").pos([0.0, 0.0, 1.0]);
//! ball.add_joint().kind(sys::mjJNT_FREE);
//! ball.add_geom().kind(sys::mjGEOM_SPHERE).size([0.1, 0.0, 0.0]);
//! let model = spec.compile()?;
//! assert_eq!(model.nv(), 6);
//! # Ok::<(), String>(())
//! ```

mod setters;

use std::ffi::{CStr, c_char};
use std::marker::PhantomData;
use std::ptr::{NonNull, null};

use crate::{Model, sys, text};

/// A world that is not compiled yet.
pub struct Spec(NonNull<sys::mjSpec>);

// SAFETY: it owns its memory.
unsafe impl Send for Spec {}

macro_rules! parts {
    ($($part:ident: $raw:ident),*) => {$(
        #[doc = concat!("`", stringify!($raw), "`, a part of a [`Spec`].")]
        pub struct $part<'a>(NonNull<sys::$raw>, PhantomData<&'a mut Spec>);

        impl $part<'_> {
            /// Of a part that MuJoCo just made or found in the spec that is borrowed.
            fn new(raw: *mut sys::$raw) -> Self {
                Self(NonNull::new(raw).expect("memory for a part"), PhantomData)
            }

            /// For what the setters leave out.
            pub fn raw(&self) -> *mut sys::$raw {
                self.0.as_ptr()
            }
        }
    )*};
}

macro_rules! named {
    ($($part:ident),*) => {$(
        impl $part<'_> {
            /// Panics if another part of its kind has the name.
            pub fn name(self, name: &str) -> Self {
                let c = text(name);
                // SAFETY: the part and its element live in the spec that is borrowed.
                let failed = unsafe { sys::mjs_setName((*self.raw()).element, c.as_ptr()) };
                assert_eq!(failed, 0, "the name `{name}` is taken");
                self
            }
        }
    )*};
}

parts!(
    Body: mjsBody, Joint: mjsJoint, Geom: mjsGeom, Site: mjsSite, Mesh: mjsMesh, HField: mjsHField, Pair: mjsPair,
    Exclude: mjsExclude, Tendon: mjsTendon, Actuator: mjsActuator, Sensor: mjsSensor, Compiler: mjsCompiler
);
named!(
    Body, Joint, Geom, Site, Mesh, HField, Pair, Exclude, Tendon, Actuator, Sensor
);

// SAFETY, for all of these: the spec or part is valid while it is borrowed, and MuJoCo keeps the parts in place.
impl Spec {
    pub fn new() -> Self {
        Self(NonNull::new(unsafe { sys::mj_makeSpec() }).expect("memory for a spec"))
    }

    pub fn raw(&self) -> *mut sys::mjSpec {
        self.0.as_ptr()
    }

    pub fn option(&mut self) -> &mut sys::mjOption {
        unsafe { &mut self.0.as_mut().option }
    }

    pub fn compiler(&mut self) -> Compiler<'_> {
        Compiler::new(unsafe { &raw mut (*self.raw()).compiler })
    }

    pub fn world(&mut self) -> Body<'_> {
        self.body("world").expect("every spec has a world")
    }

    /// `mjs_findBody`.
    pub fn body(&mut self, name: &str) -> Option<Body<'_>> {
        let found = unsafe { sys::mjs_findBody(self.raw(), text(name).as_ptr()) };
        (!found.is_null()).then(|| Body::new(found))
    }

    pub fn add_mesh(&mut self) -> Mesh<'_> {
        Mesh::new(unsafe { sys::mjs_addMesh(self.raw(), null()) })
    }

    pub fn add_hfield(&mut self) -> HField<'_> {
        HField::new(unsafe { sys::mjs_addHField(self.raw()) })
    }

    pub fn add_pair(&mut self) -> Pair<'_> {
        Pair::new(unsafe { sys::mjs_addPair(self.raw(), null()) })
    }

    pub fn add_exclude(&mut self) -> Exclude<'_> {
        Exclude::new(unsafe { sys::mjs_addExclude(self.raw()) })
    }

    pub fn add_tendon(&mut self) -> Tendon<'_> {
        Tendon::new(unsafe { sys::mjs_addTendon(self.raw(), null()) })
    }

    pub fn add_actuator(&mut self) -> Actuator<'_> {
        Actuator::new(unsafe { sys::mjs_addActuator(self.raw(), null()) })
    }

    pub fn add_sensor(&mut self) -> Sensor<'_> {
        Sensor::new(unsafe { sys::mjs_addSensor(self.raw()) })
    }

    /// `mj_compile`, or what MuJoCo says is wrong.
    pub fn compile(&mut self) -> Result<Model, String> {
        unsafe {
            match NonNull::new(sys::mj_compile(self.raw(), null())) {
                Some(model) => Ok(Model::from_raw(model)),
                None => Err(said(sys::mjs_getError(self.raw()))),
            }
        }
    }

    /// The world in MuJoCo's XML. It has to be compiled first.
    pub fn to_xml(&self) -> Result<String, String> {
        let (mut xml, mut error) = (vec![0u8; 1 << 16], [0u8; 1024]);
        loop {
            let needed = unsafe {
                sys::mj_saveXMLString(
                    self.raw(),
                    xml.as_mut_ptr().cast(),
                    xml.len() as i32,
                    error.as_mut_ptr().cast(),
                    error.len() as i32,
                )
            };
            match needed {
                0 => return Ok(unsafe { said(xml.as_ptr().cast()) }),
                1.. => xml.resize(needed as usize + 1, 0),
                _ => return Err(unsafe { said(error.as_ptr().cast()) }),
            }
        }
    }
}

/// # Safety
/// `message` is null or a string.
unsafe fn said(message: *const c_char) -> String {
    if message.is_null() {
        return "MuJoCo gives no reason".into();
    }
    unsafe { CStr::from_ptr(message) }
        .to_string_lossy()
        .into_owned()
}

impl Default for Spec {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Spec {
    fn drop(&mut self) {
        unsafe { sys::mj_deleteSpec(self.raw()) }
    }
}

impl Body<'_> {
    pub fn add_body(&mut self) -> Body<'_> {
        Body::new(unsafe { sys::mjs_addBody(self.raw(), null()) })
    }

    pub fn add_joint(&mut self) -> Joint<'_> {
        Joint::new(unsafe { sys::mjs_addJoint(self.raw(), null()) })
    }

    pub fn add_geom(&mut self) -> Geom<'_> {
        Geom::new(unsafe { sys::mjs_addGeom(self.raw(), null()) })
    }

    pub fn add_site(&mut self) -> Site<'_> {
        Site::new(unsafe { sys::mjs_addSite(self.raw(), null()) })
    }
}

impl Tendon<'_> {
    /// `mjs_wrapJoint`: its length grows by `coef` per radian or meter of the joint.
    pub fn wrap_joint(self, joint: &str, coef: f64) -> Self {
        unsafe { sys::mjs_wrapJoint(self.raw(), text(joint).as_ptr(), coef) };
        self
    }
}
