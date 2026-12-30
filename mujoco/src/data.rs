use std::ptr::{NonNull, null, null_mut};
use std::sync::Arc;

use crate::{Model, sys};

/// The state of a world, `mjData`, with its model.
pub struct Data {
    data: NonNull<sys::mjData>,
    model: Arc<Model>,
}

// SAFETY: it owns its memory; what takes `&self` doesn't write to it.
unsafe impl Send for Data {}
unsafe impl Sync for Data {}

impl Data {
    pub fn new(model: Arc<Model>) -> Self {
        // SAFETY: a valid model.
        let data = unsafe { sys::mj_makeData(model.raw()) };
        let data = NonNull::new(data).expect("memory for a model's data");
        Self { data, model }
    }

    pub fn model(&self) -> &Arc<Model> {
        &self.model
    }

    pub fn raw(&self) -> &sys::mjData {
        // SAFETY: valid for as long as `self`.
        unsafe { self.data.as_ref() }
    }

    /// # Safety
    /// Counts, addresses and pointers must stay what MuJoCo made them.
    pub unsafe fn raw_mut(&mut self) -> &mut sys::mjData {
        unsafe { self.data.as_mut() }
    }

    pub fn time(&self) -> f64 {
        self.raw().time
    }

    pub fn set_time(&mut self, time: f64) {
        // SAFETY: a plain number.
        unsafe { self.raw_mut().time = time }
    }

    /// Goes on with another model of the same layout, such as a changed copy. Panics if a size differs.
    pub fn swap_model(&mut self, model: Arc<Model>) {
        assert!(
            self.model.sizes() == model.sizes(),
            "the models have other sizes"
        );
        self.model = model;
    }

    /// `mj_step`.
    pub fn step(&mut self) {
        // SAFETY: the data is of this model.
        unsafe { sys::mj_step(self.model.raw(), self.data.as_ptr()) }
    }

    /// `mj_forward`.
    pub fn forward(&mut self) {
        // SAFETY: as in `step`.
        unsafe { sys::mj_forward(self.model.raw(), self.data.as_ptr()) }
    }

    /// `mj_rnePostConstraint`: fills `cacc`, `cfrc_int` and `cfrc_ext`.
    pub fn rne_post_constraint(&mut self) {
        // SAFETY: as in `step`.
        unsafe { sys::mj_rnePostConstraint(self.model.raw(), self.data.as_ptr()) }
    }

    /// `mj_contactForce`: force, then torque, in the contact's frame.
    pub fn contact_force(&self, contact: usize) -> [f64; 6] {
        assert!(contact < self.contact().len(), "no contact {contact}");
        let mut force = [0.0; 6];
        // SAFETY: the contact exists, and there is room for the result.
        unsafe {
            sys::mj_contactForce(
                self.model.raw(),
                self.raw(),
                contact as i32,
                force.as_mut_ptr(),
            );
        }
        force
    }

    /// `mj_objectVelocity` of a body: turning, then moving, in the world's axes or the body's (`local`).
    pub fn body_velocity(&self, body: usize, local: bool) -> [f64; 6] {
        assert!(body < self.model.nbody(), "no body {body}");
        let mut velocity = [0.0; 6];
        // SAFETY: the body exists, and there is room for the result.
        unsafe {
            sys::mj_objectVelocity(
                self.model.raw(),
                self.raw(),
                sys::mjOBJ_BODY,
                body as i32,
                velocity.as_mut_ptr(),
                i32::from(local),
            );
        }
        velocity
    }

    /// `mj_geomDistance`: at most `max`, negative for geoms inside each other.
    pub fn geom_distance(&mut self, a: usize, b: usize, max: f64) -> f64 {
        assert!(a.max(b) < self.model.ngeom(), "no geom {a} or {b}");
        // SAFETY: both geoms exist; the points in between are not asked for.
        unsafe {
            sys::mj_geomDistance(
                self.model.raw(),
                self.data.as_ptr(),
                a as i32,
                b as i32,
                max,
                null_mut(),
            )
        }
    }

    /// `mj_applyFT`: adds a force and a torque at a point of a body to `qfrc`.
    pub fn apply_ft(
        &mut self,
        force: &[f64; 3],
        torque: &[f64; 3],
        point: &[f64; 3],
        body: usize,
        qfrc: &mut [f64],
    ) {
        assert!(body < self.model.nbody(), "no body {body}");
        assert_eq!(qfrc.len(), self.model.nv(), "one per degree of freedom");
        // SAFETY: the body exists, and `qfrc` has room.
        unsafe {
            sys::mj_applyFT(
                self.model.raw(),
                self.data.as_ptr(),
                force.as_ptr(),
                torque.as_ptr(),
                point.as_ptr(),
                body as i32,
                qfrc.as_mut_ptr(),
            );
        }
    }

    /// `mj_ray`: the first geom along `direction` that isn't of `without`, and how many lengths of `direction` away.
    pub fn ray(
        &self,
        from: &[f64; 3],
        direction: &[f64; 3],
        without: Option<usize>,
    ) -> Option<(usize, f64)> {
        let mut geom = -1;
        // SAFETY: all pointers are valid or null where MuJoCo allows it; it only compares the body left out.
        let distance = unsafe {
            sys::mj_ray(
                self.model.raw(),
                self.raw(),
                from.as_ptr(),
                direction.as_ptr(),
                null(),
                true,
                body_or_none(without),
                &mut geom,
                null_mut(),
            )
        };
        Some((usize::try_from(geom).ok()?, distance))
    }

    /// `mj_multiRay`: as [`ray`](Self::ray) for many from one point, much faster together, up to `cutoff`.
    pub fn multi_ray(
        &mut self,
        from: &[f64; 3],
        directions: &[[f64; 3]],
        without: Option<usize>,
        cutoff: f64,
    ) -> Vec<Option<(usize, f64)>> {
        let (mut geoms, mut distances) = (vec![-1; directions.len()], vec![0.0; directions.len()]);
        // SAFETY: as in `ray`, with room for a geom and a distance per ray.
        unsafe {
            sys::mj_multiRay(
                self.model.raw(),
                self.data.as_ptr(),
                from.as_ptr(),
                directions.as_ptr().cast(),
                null(),
                true,
                body_or_none(without),
                geoms.as_mut_ptr(),
                distances.as_mut_ptr(),
                null_mut(),
                directions.len() as i32,
                cutoff,
            );
        }
        let hits = geoms.into_iter().zip(distances);
        hits.map(|(geom, distance)| Some((usize::try_from(geom).ok()?, distance)))
            .collect()
    }
}

fn body_or_none(body: Option<usize>) -> i32 {
    body.map_or(-1, |body| body as i32)
}

impl Drop for Data {
    fn drop(&mut self) {
        // SAFETY: owned, and not used again.
        unsafe { sys::mj_deleteData(self.data.as_ptr()) }
    }
}
