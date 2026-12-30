// Written by scripts/generate.py. Don't edit.

use super::*;

impl Body<'_> {
    pub fn childclass(self, childclass: &str) -> Self {
        let value = text(childclass);
        unsafe { sys::mjs_setString((*self.raw()).childclass, value.as_ptr()) };
        self
    }
    pub fn pos(self, pos: [f64; 3]) -> Self {
        unsafe { (*self.raw()).pos = pos };
        self
    }
    pub fn quat(self, quat: [f64; 4]) -> Self {
        unsafe { (*self.raw()).quat = quat };
        self
    }
    pub fn mass(self, mass: f64) -> Self {
        unsafe { (*self.raw()).mass = mass };
        self
    }
    pub fn ipos(self, ipos: [f64; 3]) -> Self {
        unsafe { (*self.raw()).ipos = ipos };
        self
    }
    pub fn iquat(self, iquat: [f64; 4]) -> Self {
        unsafe { (*self.raw()).iquat = iquat };
        self
    }
    pub fn inertia(self, inertia: [f64; 3]) -> Self {
        unsafe { (*self.raw()).inertia = inertia };
        self
    }
    pub fn fullinertia(self, fullinertia: [f64; 6]) -> Self {
        unsafe { (*self.raw()).fullinertia = fullinertia };
        self
    }
    pub fn mocap(self, mocap: sys::mjtBool) -> Self {
        unsafe { (*self.raw()).mocap = mocap };
        self
    }
    pub fn gravcomp(self, gravcomp: f64) -> Self {
        unsafe { (*self.raw()).gravcomp = gravcomp };
        self
    }
    pub fn sleep(self, sleep: sys::mjtSleepPolicy) -> Self {
        unsafe { (*self.raw()).sleep = sleep };
        self
    }
    pub fn simple(self, simple: sys::mjtByte) -> Self {
        unsafe { (*self.raw()).simple = simple };
        self
    }
    pub fn fuse(self, fuse: sys::mjtByte) -> Self {
        unsafe { (*self.raw()).fuse = fuse };
        self
    }
    pub fn userdata(self, userdata: &[f64]) -> Self {
        unsafe {
            sys::mjs_setDouble(
                (*self.raw()).userdata,
                userdata.as_ptr(),
                userdata.len() as i32,
            )
        };
        self
    }
    pub fn explicitinertial(self, explicitinertial: sys::mjtBool) -> Self {
        unsafe { (*self.raw()).explicitinertial = explicitinertial };
        self
    }
    pub fn info(self, info: &str) -> Self {
        let value = text(info);
        unsafe { sys::mjs_setString((*self.raw()).info, value.as_ptr()) };
        self
    }
}

impl Joint<'_> {
    pub fn kind(self, kind: sys::mjtJoint) -> Self {
        unsafe { (*self.raw()).type_ = kind };
        self
    }
    pub fn pos(self, pos: [f64; 3]) -> Self {
        unsafe { (*self.raw()).pos = pos };
        self
    }
    pub fn axis(self, axis: [f64; 3]) -> Self {
        unsafe { (*self.raw()).axis = axis };
        self
    }
    pub fn reference(self, reference: f64) -> Self {
        unsafe { (*self.raw()).ref_ = reference };
        self
    }
    pub fn align(self, align: sys::mjtAlignFree) -> Self {
        unsafe { (*self.raw()).align = align };
        self
    }
    pub fn stiffness(self, stiffness: [f64; 3]) -> Self {
        unsafe { (*self.raw()).stiffness = stiffness };
        self
    }
    pub fn springref(self, springref: f64) -> Self {
        unsafe { (*self.raw()).springref = springref };
        self
    }
    pub fn springyield(self, springyield: f64) -> Self {
        unsafe { (*self.raw()).springyield = springyield };
        self
    }
    pub fn springdamper(self, springdamper: [f64; 2]) -> Self {
        unsafe { (*self.raw()).springdamper = springdamper };
        self
    }
    pub fn limited(self, limited: sys::mjtLimited) -> Self {
        unsafe { (*self.raw()).limited = limited };
        self
    }
    pub fn range(self, range: [f64; 2]) -> Self {
        unsafe { (*self.raw()).range = range };
        self
    }
    pub fn margin(self, margin: f64) -> Self {
        unsafe { (*self.raw()).margin = margin };
        self
    }
    pub fn solref_limit(self, solref_limit: [f64; 2]) -> Self {
        unsafe { (*self.raw()).solref_limit = solref_limit };
        self
    }
    pub fn solimp_limit(self, solimp_limit: [f64; 5]) -> Self {
        unsafe { (*self.raw()).solimp_limit = solimp_limit };
        self
    }
    pub fn actfrclimited(self, actfrclimited: sys::mjtLimited) -> Self {
        unsafe { (*self.raw()).actfrclimited = actfrclimited };
        self
    }
    pub fn actfrcrange(self, actfrcrange: [f64; 2]) -> Self {
        unsafe { (*self.raw()).actfrcrange = actfrcrange };
        self
    }
    pub fn armature(self, armature: f64) -> Self {
        unsafe { (*self.raw()).armature = armature };
        self
    }
    pub fn damping(self, damping: [f64; 3]) -> Self {
        unsafe { (*self.raw()).damping = damping };
        self
    }
    pub fn frictionloss(self, frictionloss: f64) -> Self {
        unsafe { (*self.raw()).frictionloss = frictionloss };
        self
    }
    pub fn solref_friction(self, solref_friction: [f64; 2]) -> Self {
        unsafe { (*self.raw()).solref_friction = solref_friction };
        self
    }
    pub fn solimp_friction(self, solimp_friction: [f64; 5]) -> Self {
        unsafe { (*self.raw()).solimp_friction = solimp_friction };
        self
    }
    pub fn group(self, group: i32) -> Self {
        unsafe { (*self.raw()).group = group };
        self
    }
    pub fn actgravcomp(self, actgravcomp: sys::mjtBool) -> Self {
        unsafe { (*self.raw()).actgravcomp = actgravcomp };
        self
    }
    pub fn userdata(self, userdata: &[f64]) -> Self {
        unsafe {
            sys::mjs_setDouble(
                (*self.raw()).userdata,
                userdata.as_ptr(),
                userdata.len() as i32,
            )
        };
        self
    }
    pub fn info(self, info: &str) -> Self {
        let value = text(info);
        unsafe { sys::mjs_setString((*self.raw()).info, value.as_ptr()) };
        self
    }
}

impl Geom<'_> {
    pub fn kind(self, kind: sys::mjtGeom) -> Self {
        unsafe { (*self.raw()).type_ = kind };
        self
    }
    pub fn pos(self, pos: [f64; 3]) -> Self {
        unsafe { (*self.raw()).pos = pos };
        self
    }
    pub fn quat(self, quat: [f64; 4]) -> Self {
        unsafe { (*self.raw()).quat = quat };
        self
    }
    pub fn fromto(self, fromto: [f64; 6]) -> Self {
        unsafe { (*self.raw()).fromto = fromto };
        self
    }
    pub fn size(self, size: [f64; 3]) -> Self {
        unsafe { (*self.raw()).size = size };
        self
    }
    pub fn contype(self, contype: i32) -> Self {
        unsafe { (*self.raw()).contype = contype };
        self
    }
    pub fn conaffinity(self, conaffinity: i32) -> Self {
        unsafe { (*self.raw()).conaffinity = conaffinity };
        self
    }
    pub fn condim(self, condim: i32) -> Self {
        unsafe { (*self.raw()).condim = condim };
        self
    }
    pub fn priority(self, priority: i32) -> Self {
        unsafe { (*self.raw()).priority = priority };
        self
    }
    pub fn friction(self, friction: [f64; 3]) -> Self {
        unsafe { (*self.raw()).friction = friction };
        self
    }
    pub fn solref(self, solref: [f64; 2]) -> Self {
        unsafe { (*self.raw()).solref = solref };
        self
    }
    pub fn solimp(self, solimp: [f64; 5]) -> Self {
        unsafe { (*self.raw()).solimp = solimp };
        self
    }
    pub fn margin(self, margin: f64) -> Self {
        unsafe { (*self.raw()).margin = margin };
        self
    }
    pub fn gap(self, gap: f64) -> Self {
        unsafe { (*self.raw()).gap = gap };
        self
    }
    pub fn surfacevel(self, surfacevel: [f64; 6]) -> Self {
        unsafe { (*self.raw()).surfacevel = surfacevel };
        self
    }
    pub fn adhesion(self, adhesion: f64) -> Self {
        unsafe { (*self.raw()).adhesion = adhesion };
        self
    }
    pub fn mass(self, mass: f64) -> Self {
        unsafe { (*self.raw()).mass = mass };
        self
    }
    pub fn density(self, density: f64) -> Self {
        unsafe { (*self.raw()).density = density };
        self
    }
    pub fn typeinertia(self, typeinertia: sys::mjtGeomInertia) -> Self {
        unsafe { (*self.raw()).typeinertia = typeinertia };
        self
    }
    pub fn fluid_ellipsoid(self, fluid_ellipsoid: f64) -> Self {
        unsafe { (*self.raw()).fluid_ellipsoid = fluid_ellipsoid };
        self
    }
    pub fn fluid_coefs(self, fluid_coefs: [f64; 5]) -> Self {
        unsafe { (*self.raw()).fluid_coefs = fluid_coefs };
        self
    }
    pub fn material(self, material: &str) -> Self {
        let value = text(material);
        unsafe { sys::mjs_setString((*self.raw()).material, value.as_ptr()) };
        self
    }
    pub fn rgba(self, rgba: [f32; 4]) -> Self {
        unsafe { (*self.raw()).rgba = rgba };
        self
    }
    pub fn group(self, group: i32) -> Self {
        unsafe { (*self.raw()).group = group };
        self
    }
    pub fn castshadow(self, castshadow: sys::mjtBool) -> Self {
        unsafe { (*self.raw()).castshadow = castshadow };
        self
    }
    pub fn hfieldname(self, hfieldname: &str) -> Self {
        let value = text(hfieldname);
        unsafe { sys::mjs_setString((*self.raw()).hfieldname, value.as_ptr()) };
        self
    }
    pub fn meshname(self, meshname: &str) -> Self {
        let value = text(meshname);
        unsafe { sys::mjs_setString((*self.raw()).meshname, value.as_ptr()) };
        self
    }
    pub fn fitscale(self, fitscale: f64) -> Self {
        unsafe { (*self.raw()).fitscale = fitscale };
        self
    }
    pub fn userdata(self, userdata: &[f64]) -> Self {
        unsafe {
            sys::mjs_setDouble(
                (*self.raw()).userdata,
                userdata.as_ptr(),
                userdata.len() as i32,
            )
        };
        self
    }
    pub fn info(self, info: &str) -> Self {
        let value = text(info);
        unsafe { sys::mjs_setString((*self.raw()).info, value.as_ptr()) };
        self
    }
}

impl Site<'_> {
    pub fn pos(self, pos: [f64; 3]) -> Self {
        unsafe { (*self.raw()).pos = pos };
        self
    }
    pub fn quat(self, quat: [f64; 4]) -> Self {
        unsafe { (*self.raw()).quat = quat };
        self
    }
    pub fn fromto(self, fromto: [f64; 6]) -> Self {
        unsafe { (*self.raw()).fromto = fromto };
        self
    }
    pub fn size(self, size: [f64; 3]) -> Self {
        unsafe { (*self.raw()).size = size };
        self
    }
    pub fn kind(self, kind: sys::mjtGeom) -> Self {
        unsafe { (*self.raw()).type_ = kind };
        self
    }
    pub fn material(self, material: &str) -> Self {
        let value = text(material);
        unsafe { sys::mjs_setString((*self.raw()).material, value.as_ptr()) };
        self
    }
    pub fn group(self, group: i32) -> Self {
        unsafe { (*self.raw()).group = group };
        self
    }
    pub fn rgba(self, rgba: [f32; 4]) -> Self {
        unsafe { (*self.raw()).rgba = rgba };
        self
    }
    pub fn meshname(self, meshname: &str) -> Self {
        let value = text(meshname);
        unsafe { sys::mjs_setString((*self.raw()).meshname, value.as_ptr()) };
        self
    }
    pub fn userdata(self, userdata: &[f64]) -> Self {
        unsafe {
            sys::mjs_setDouble(
                (*self.raw()).userdata,
                userdata.as_ptr(),
                userdata.len() as i32,
            )
        };
        self
    }
    pub fn info(self, info: &str) -> Self {
        let value = text(info);
        unsafe { sys::mjs_setString((*self.raw()).info, value.as_ptr()) };
        self
    }
}

impl Mesh<'_> {
    pub fn content_type(self, content_type: &str) -> Self {
        let value = text(content_type);
        unsafe { sys::mjs_setString((*self.raw()).content_type, value.as_ptr()) };
        self
    }
    pub fn file(self, file: &str) -> Self {
        let value = text(file);
        unsafe { sys::mjs_setString((*self.raw()).file, value.as_ptr()) };
        self
    }
    pub fn refpos(self, refpos: [f64; 3]) -> Self {
        unsafe { (*self.raw()).refpos = refpos };
        self
    }
    pub fn refquat(self, refquat: [f64; 4]) -> Self {
        unsafe { (*self.raw()).refquat = refquat };
        self
    }
    pub fn scale(self, scale: [f64; 3]) -> Self {
        unsafe { (*self.raw()).scale = scale };
        self
    }
    pub fn inertia(self, inertia: sys::mjtMeshInertia) -> Self {
        unsafe { (*self.raw()).inertia = inertia };
        self
    }
    pub fn smoothnormal(self, smoothnormal: sys::mjtBool) -> Self {
        unsafe { (*self.raw()).smoothnormal = smoothnormal };
        self
    }
    pub fn needsdf(self, needsdf: sys::mjtBool) -> Self {
        unsafe { (*self.raw()).needsdf = needsdf };
        self
    }
    pub fn needhull(self, needhull: sys::mjtBool) -> Self {
        unsafe { (*self.raw()).needhull = needhull };
        self
    }
    pub fn maxhullvert(self, maxhullvert: i32) -> Self {
        unsafe { (*self.raw()).maxhullvert = maxhullvert };
        self
    }
    pub fn uservert(self, uservert: &[f32]) -> Self {
        unsafe {
            sys::mjs_setFloat(
                (*self.raw()).uservert,
                uservert.as_ptr(),
                uservert.len() as i32,
            )
        };
        self
    }
    pub fn usernormal(self, usernormal: &[f32]) -> Self {
        unsafe {
            sys::mjs_setFloat(
                (*self.raw()).usernormal,
                usernormal.as_ptr(),
                usernormal.len() as i32,
            )
        };
        self
    }
    pub fn usertexcoord(self, usertexcoord: &[f32]) -> Self {
        unsafe {
            sys::mjs_setFloat(
                (*self.raw()).usertexcoord,
                usertexcoord.as_ptr(),
                usertexcoord.len() as i32,
            )
        };
        self
    }
    pub fn userface(self, userface: &[i32]) -> Self {
        unsafe {
            sys::mjs_setInt(
                (*self.raw()).userface,
                userface.as_ptr(),
                userface.len() as i32,
            )
        };
        self
    }
    pub fn userfacenormal(self, userfacenormal: &[i32]) -> Self {
        unsafe {
            sys::mjs_setInt(
                (*self.raw()).userfacenormal,
                userfacenormal.as_ptr(),
                userfacenormal.len() as i32,
            )
        };
        self
    }
    pub fn userfacetexcoord(self, userfacetexcoord: &[i32]) -> Self {
        unsafe {
            sys::mjs_setInt(
                (*self.raw()).userfacetexcoord,
                userfacetexcoord.as_ptr(),
                userfacetexcoord.len() as i32,
            )
        };
        self
    }
    pub fn usernode(self, usernode: &[f64]) -> Self {
        unsafe {
            sys::mjs_setDouble(
                (*self.raw()).usernode,
                usernode.as_ptr(),
                usernode.len() as i32,
            )
        };
        self
    }
    pub fn usertet(self, usertet: &[i32]) -> Self {
        unsafe {
            sys::mjs_setInt(
                (*self.raw()).usertet,
                usertet.as_ptr(),
                usertet.len() as i32,
            )
        };
        self
    }
    pub fn material(self, material: &str) -> Self {
        let value = text(material);
        unsafe { sys::mjs_setString((*self.raw()).material, value.as_ptr()) };
        self
    }
    pub fn octree_maxdepth(self, octree_maxdepth: i32) -> Self {
        unsafe { (*self.raw()).octree_maxdepth = octree_maxdepth };
        self
    }
    pub fn info(self, info: &str) -> Self {
        let value = text(info);
        unsafe { sys::mjs_setString((*self.raw()).info, value.as_ptr()) };
        self
    }
}

impl HField<'_> {
    pub fn content_type(self, content_type: &str) -> Self {
        let value = text(content_type);
        unsafe { sys::mjs_setString((*self.raw()).content_type, value.as_ptr()) };
        self
    }
    pub fn file(self, file: &str) -> Self {
        let value = text(file);
        unsafe { sys::mjs_setString((*self.raw()).file, value.as_ptr()) };
        self
    }
    pub fn size(self, size: [f64; 4]) -> Self {
        unsafe { (*self.raw()).size = size };
        self
    }
    pub fn nrow(self, nrow: i32) -> Self {
        unsafe { (*self.raw()).nrow = nrow };
        self
    }
    pub fn ncol(self, ncol: i32) -> Self {
        unsafe { (*self.raw()).ncol = ncol };
        self
    }
    pub fn userdata(self, userdata: &[f32]) -> Self {
        unsafe {
            sys::mjs_setFloat(
                (*self.raw()).userdata,
                userdata.as_ptr(),
                userdata.len() as i32,
            )
        };
        self
    }
    pub fn info(self, info: &str) -> Self {
        let value = text(info);
        unsafe { sys::mjs_setString((*self.raw()).info, value.as_ptr()) };
        self
    }
}

impl Pair<'_> {
    pub fn geomname1(self, geomname1: &str) -> Self {
        let value = text(geomname1);
        unsafe { sys::mjs_setString((*self.raw()).geomname1, value.as_ptr()) };
        self
    }
    pub fn geomname2(self, geomname2: &str) -> Self {
        let value = text(geomname2);
        unsafe { sys::mjs_setString((*self.raw()).geomname2, value.as_ptr()) };
        self
    }
    pub fn condim(self, condim: i32) -> Self {
        unsafe { (*self.raw()).condim = condim };
        self
    }
    pub fn solref(self, solref: [f64; 2]) -> Self {
        unsafe { (*self.raw()).solref = solref };
        self
    }
    pub fn solreffriction(self, solreffriction: [f64; 2]) -> Self {
        unsafe { (*self.raw()).solreffriction = solreffriction };
        self
    }
    pub fn solimp(self, solimp: [f64; 5]) -> Self {
        unsafe { (*self.raw()).solimp = solimp };
        self
    }
    pub fn margin(self, margin: f64) -> Self {
        unsafe { (*self.raw()).margin = margin };
        self
    }
    pub fn gap(self, gap: f64) -> Self {
        unsafe { (*self.raw()).gap = gap };
        self
    }
    pub fn adhesion(self, adhesion: f64) -> Self {
        unsafe { (*self.raw()).adhesion = adhesion };
        self
    }
    pub fn friction(self, friction: [f64; 5]) -> Self {
        unsafe { (*self.raw()).friction = friction };
        self
    }
    pub fn info(self, info: &str) -> Self {
        let value = text(info);
        unsafe { sys::mjs_setString((*self.raw()).info, value.as_ptr()) };
        self
    }
}

impl Exclude<'_> {
    pub fn bodyname1(self, bodyname1: &str) -> Self {
        let value = text(bodyname1);
        unsafe { sys::mjs_setString((*self.raw()).bodyname1, value.as_ptr()) };
        self
    }
    pub fn bodyname2(self, bodyname2: &str) -> Self {
        let value = text(bodyname2);
        unsafe { sys::mjs_setString((*self.raw()).bodyname2, value.as_ptr()) };
        self
    }
    pub fn info(self, info: &str) -> Self {
        let value = text(info);
        unsafe { sys::mjs_setString((*self.raw()).info, value.as_ptr()) };
        self
    }
}

impl Tendon<'_> {
    pub fn stiffness(self, stiffness: [f64; 3]) -> Self {
        unsafe { (*self.raw()).stiffness = stiffness };
        self
    }
    pub fn springlength(self, springlength: [f64; 2]) -> Self {
        unsafe { (*self.raw()).springlength = springlength };
        self
    }
    pub fn springyield(self, springyield: f64) -> Self {
        unsafe { (*self.raw()).springyield = springyield };
        self
    }
    pub fn damping(self, damping: [f64; 3]) -> Self {
        unsafe { (*self.raw()).damping = damping };
        self
    }
    pub fn frictionloss(self, frictionloss: f64) -> Self {
        unsafe { (*self.raw()).frictionloss = frictionloss };
        self
    }
    pub fn tensionref(self, tensionref: sys::mjtTendonRef) -> Self {
        unsafe { (*self.raw()).tensionref = tensionref };
        self
    }
    pub fn solref_friction(self, solref_friction: [f64; 2]) -> Self {
        unsafe { (*self.raw()).solref_friction = solref_friction };
        self
    }
    pub fn solimp_friction(self, solimp_friction: [f64; 5]) -> Self {
        unsafe { (*self.raw()).solimp_friction = solimp_friction };
        self
    }
    pub fn armature(self, armature: f64) -> Self {
        unsafe { (*self.raw()).armature = armature };
        self
    }
    pub fn limited(self, limited: sys::mjtLimited) -> Self {
        unsafe { (*self.raw()).limited = limited };
        self
    }
    pub fn actfrclimited(self, actfrclimited: sys::mjtLimited) -> Self {
        unsafe { (*self.raw()).actfrclimited = actfrclimited };
        self
    }
    pub fn range(self, range: [f64; 2]) -> Self {
        unsafe { (*self.raw()).range = range };
        self
    }
    pub fn actfrcrange(self, actfrcrange: [f64; 2]) -> Self {
        unsafe { (*self.raw()).actfrcrange = actfrcrange };
        self
    }
    pub fn margin(self, margin: f64) -> Self {
        unsafe { (*self.raw()).margin = margin };
        self
    }
    pub fn solref_limit(self, solref_limit: [f64; 2]) -> Self {
        unsafe { (*self.raw()).solref_limit = solref_limit };
        self
    }
    pub fn solimp_limit(self, solimp_limit: [f64; 5]) -> Self {
        unsafe { (*self.raw()).solimp_limit = solimp_limit };
        self
    }
    pub fn material(self, material: &str) -> Self {
        let value = text(material);
        unsafe { sys::mjs_setString((*self.raw()).material, value.as_ptr()) };
        self
    }
    pub fn width(self, width: f64) -> Self {
        unsafe { (*self.raw()).width = width };
        self
    }
    pub fn rgba(self, rgba: [f32; 4]) -> Self {
        unsafe { (*self.raw()).rgba = rgba };
        self
    }
    pub fn group(self, group: i32) -> Self {
        unsafe { (*self.raw()).group = group };
        self
    }
    pub fn userdata(self, userdata: &[f64]) -> Self {
        unsafe {
            sys::mjs_setDouble(
                (*self.raw()).userdata,
                userdata.as_ptr(),
                userdata.len() as i32,
            )
        };
        self
    }
    pub fn info(self, info: &str) -> Self {
        let value = text(info);
        unsafe { sys::mjs_setString((*self.raw()).info, value.as_ptr()) };
        self
    }
}

impl Actuator<'_> {
    pub fn kind(self, kind: sys::mjtActuator) -> Self {
        unsafe { (*self.raw()).type_ = kind };
        self
    }
    pub fn gaintype(self, gaintype: sys::mjtGain) -> Self {
        unsafe { (*self.raw()).gaintype = gaintype };
        self
    }
    pub fn gainprm(self, gainprm: [f64; 10]) -> Self {
        unsafe { (*self.raw()).gainprm = gainprm };
        self
    }
    pub fn biastype(self, biastype: sys::mjtBias) -> Self {
        unsafe { (*self.raw()).biastype = biastype };
        self
    }
    pub fn biasprm(self, biasprm: [f64; 10]) -> Self {
        unsafe { (*self.raw()).biasprm = biasprm };
        self
    }
    pub fn dyntype(self, dyntype: sys::mjtDyn) -> Self {
        unsafe { (*self.raw()).dyntype = dyntype };
        self
    }
    pub fn dynprm(self, dynprm: [f64; 10]) -> Self {
        unsafe { (*self.raw()).dynprm = dynprm };
        self
    }
    pub fn actdim(self, actdim: i32) -> Self {
        unsafe { (*self.raw()).actdim = actdim };
        self
    }
    pub fn ctrlspec(self, ctrlspec: i32) -> Self {
        unsafe { (*self.raw()).ctrlspec = ctrlspec };
        self
    }
    pub fn velrange(self, velrange: [f64; 2]) -> Self {
        unsafe { (*self.raw()).velrange = velrange };
        self
    }
    pub fn ffrange(self, ffrange: [f64; 2]) -> Self {
        unsafe { (*self.raw()).ffrange = ffrange };
        self
    }
    pub fn actearly(self, actearly: sys::mjtBool) -> Self {
        unsafe { (*self.raw()).actearly = actearly };
        self
    }
    pub fn trntype(self, trntype: sys::mjtTrn) -> Self {
        unsafe { (*self.raw()).trntype = trntype };
        self
    }
    pub fn gear(self, gear: [f64; 6]) -> Self {
        unsafe { (*self.raw()).gear = gear };
        self
    }
    pub fn target(self, target: &str) -> Self {
        let value = text(target);
        unsafe { sys::mjs_setString((*self.raw()).target, value.as_ptr()) };
        self
    }
    pub fn refsite(self, refsite: &str) -> Self {
        let value = text(refsite);
        unsafe { sys::mjs_setString((*self.raw()).refsite, value.as_ptr()) };
        self
    }
    pub fn slidersite(self, slidersite: &str) -> Self {
        let value = text(slidersite);
        unsafe { sys::mjs_setString((*self.raw()).slidersite, value.as_ptr()) };
        self
    }
    pub fn cranklength(self, cranklength: f64) -> Self {
        unsafe { (*self.raw()).cranklength = cranklength };
        self
    }
    pub fn lengthrange(self, lengthrange: [f64; 2]) -> Self {
        unsafe { (*self.raw()).lengthrange = lengthrange };
        self
    }
    pub fn inheritrange(self, inheritrange: f64) -> Self {
        unsafe { (*self.raw()).inheritrange = inheritrange };
        self
    }
    pub fn damping(self, damping: [f64; 3]) -> Self {
        unsafe { (*self.raw()).damping = damping };
        self
    }
    pub fn armature(self, armature: f64) -> Self {
        unsafe { (*self.raw()).armature = armature };
        self
    }
    pub fn ctrllimited(self, ctrllimited: sys::mjtLimited) -> Self {
        unsafe { (*self.raw()).ctrllimited = ctrllimited };
        self
    }
    pub fn ctrlrange(self, ctrlrange: [f64; 2]) -> Self {
        unsafe { (*self.raw()).ctrlrange = ctrlrange };
        self
    }
    pub fn forcelimited(self, forcelimited: sys::mjtLimited) -> Self {
        unsafe { (*self.raw()).forcelimited = forcelimited };
        self
    }
    pub fn forcerange(self, forcerange: [f64; 2]) -> Self {
        unsafe { (*self.raw()).forcerange = forcerange };
        self
    }
    pub fn actlimited(self, actlimited: sys::mjtLimited) -> Self {
        unsafe { (*self.raw()).actlimited = actlimited };
        self
    }
    pub fn actrange(self, actrange: [f64; 2]) -> Self {
        unsafe { (*self.raw()).actrange = actrange };
        self
    }
    pub fn group(self, group: i32) -> Self {
        unsafe { (*self.raw()).group = group };
        self
    }
    pub fn nsample(self, nsample: i32) -> Self {
        unsafe { (*self.raw()).nsample = nsample };
        self
    }
    pub fn interp(self, interp: i32) -> Self {
        unsafe { (*self.raw()).interp = interp };
        self
    }
    pub fn delay(self, delay: f64) -> Self {
        unsafe { (*self.raw()).delay = delay };
        self
    }
    pub fn userdata(self, userdata: &[f64]) -> Self {
        unsafe {
            sys::mjs_setDouble(
                (*self.raw()).userdata,
                userdata.as_ptr(),
                userdata.len() as i32,
            )
        };
        self
    }
    pub fn info(self, info: &str) -> Self {
        let value = text(info);
        unsafe { sys::mjs_setString((*self.raw()).info, value.as_ptr()) };
        self
    }
}

impl Sensor<'_> {
    pub fn kind(self, kind: sys::mjtSensor) -> Self {
        unsafe { (*self.raw()).type_ = kind };
        self
    }
    pub fn objtype(self, objtype: sys::mjtObj) -> Self {
        unsafe { (*self.raw()).objtype = objtype };
        self
    }
    pub fn objname(self, objname: &str) -> Self {
        let value = text(objname);
        unsafe { sys::mjs_setString((*self.raw()).objname, value.as_ptr()) };
        self
    }
    pub fn reftype(self, reftype: sys::mjtObj) -> Self {
        unsafe { (*self.raw()).reftype = reftype };
        self
    }
    pub fn refname(self, refname: &str) -> Self {
        let value = text(refname);
        unsafe { sys::mjs_setString((*self.raw()).refname, value.as_ptr()) };
        self
    }
    pub fn intprm(self, intprm: [i32; 3]) -> Self {
        unsafe { (*self.raw()).intprm = intprm };
        self
    }
    pub fn datatype(self, datatype: sys::mjtDataType) -> Self {
        unsafe { (*self.raw()).datatype = datatype };
        self
    }
    pub fn needstage(self, needstage: sys::mjtStage) -> Self {
        unsafe { (*self.raw()).needstage = needstage };
        self
    }
    pub fn dim(self, dim: i32) -> Self {
        unsafe { (*self.raw()).dim = dim };
        self
    }
    pub fn cutoff(self, cutoff: f64) -> Self {
        unsafe { (*self.raw()).cutoff = cutoff };
        self
    }
    pub fn noise(self, noise: f64) -> Self {
        unsafe { (*self.raw()).noise = noise };
        self
    }
    pub fn nsample(self, nsample: i32) -> Self {
        unsafe { (*self.raw()).nsample = nsample };
        self
    }
    pub fn interp(self, interp: i32) -> Self {
        unsafe { (*self.raw()).interp = interp };
        self
    }
    pub fn delay(self, delay: f64) -> Self {
        unsafe { (*self.raw()).delay = delay };
        self
    }
    pub fn interval(self, interval: [f64; 2]) -> Self {
        unsafe { (*self.raw()).interval = interval };
        self
    }
    pub fn userdata(self, userdata: &[f64]) -> Self {
        unsafe {
            sys::mjs_setDouble(
                (*self.raw()).userdata,
                userdata.as_ptr(),
                userdata.len() as i32,
            )
        };
        self
    }
    pub fn info(self, info: &str) -> Self {
        let value = text(info);
        unsafe { sys::mjs_setString((*self.raw()).info, value.as_ptr()) };
        self
    }
}

impl Compiler<'_> {
    pub fn autolimits(self, autolimits: sys::mjtBool) -> Self {
        unsafe { (*self.raw()).autolimits = autolimits };
        self
    }
    pub fn boundmass(self, boundmass: f64) -> Self {
        unsafe { (*self.raw()).boundmass = boundmass };
        self
    }
    pub fn boundinertia(self, boundinertia: f64) -> Self {
        unsafe { (*self.raw()).boundinertia = boundinertia };
        self
    }
    pub fn settotalmass(self, settotalmass: f64) -> Self {
        unsafe { (*self.raw()).settotalmass = settotalmass };
        self
    }
    pub fn balanceinertia(self, balanceinertia: sys::mjtBool) -> Self {
        unsafe { (*self.raw()).balanceinertia = balanceinertia };
        self
    }
    pub fn fitaabb(self, fitaabb: sys::mjtBool) -> Self {
        unsafe { (*self.raw()).fitaabb = fitaabb };
        self
    }
    pub fn degree(self, degree: sys::mjtBool) -> Self {
        unsafe { (*self.raw()).degree = degree };
        self
    }
    pub fn eulerseq(self, eulerseq: [std::ffi::c_char; 3]) -> Self {
        unsafe { (*self.raw()).eulerseq = eulerseq };
        self
    }
    pub fn discardvisual(self, discardvisual: sys::mjtBool) -> Self {
        unsafe { (*self.raw()).discardvisual = discardvisual };
        self
    }
    pub fn usethread(self, usethread: sys::mjtBool) -> Self {
        unsafe { (*self.raw()).usethread = usethread };
        self
    }
    pub fn fusestatic(self, fusestatic: sys::mjtBool) -> Self {
        unsafe { (*self.raw()).fusestatic = fusestatic };
        self
    }
    pub fn inertiafromgeom(self, inertiafromgeom: sys::mjtInertiaFromGeom) -> Self {
        unsafe { (*self.raw()).inertiafromgeom = inertiafromgeom };
        self
    }
    pub fn inertiagrouprange(self, inertiagrouprange: [i32; 2]) -> Self {
        unsafe { (*self.raw()).inertiagrouprange = inertiagrouprange };
        self
    }
    pub fn saveinertial(self, saveinertial: sys::mjtBool) -> Self {
        unsafe { (*self.raw()).saveinertial = saveinertial };
        self
    }
    pub fn savecompiled(self, savecompiled: sys::mjtBool) -> Self {
        unsafe { (*self.raw()).savecompiled = savecompiled };
        self
    }
    pub fn savecanonical(self, savecanonical: sys::mjtBool) -> Self {
        unsafe { (*self.raw()).savecanonical = savecanonical };
        self
    }
    pub fn alignfree(self, alignfree: sys::mjtBool) -> Self {
        unsafe { (*self.raw()).alignfree = alignfree };
        self
    }
    pub fn conflict(self, conflict: sys::mjtConflict) -> Self {
        unsafe { (*self.raw()).conflict = conflict };
        self
    }
    pub fn passthrough(self, passthrough: sys::mjtPassthrough) -> Self {
        unsafe { (*self.raw()).passthrough = passthrough };
        self
    }
    pub fn meshdir(self, meshdir: &str) -> Self {
        let value = text(meshdir);
        unsafe { sys::mjs_setString((*self.raw()).meshdir, value.as_ptr()) };
        self
    }
    pub fn texturedir(self, texturedir: &str) -> Self {
        let value = text(texturedir);
        unsafe { sys::mjs_setString((*self.raw()).texturedir, value.as_ptr()) };
        self
    }
    pub fn authored(self, authored: u64) -> Self {
        unsafe { (*self.raw()).authored = authored };
        self
    }
}
