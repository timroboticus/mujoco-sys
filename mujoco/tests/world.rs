use std::sync::Arc;

use mujoco::{Data, Model, Spec, spec::Body, sys};

fn floor(spec: &mut Spec) {
    let mut world = spec.world();
    let floor = world.add_geom().name("floor").kind(sys::mjGEOM_BOX);
    floor.size([5.0, 5.0, 0.5]).pos([0.0, 0.0, -0.5]);
}

fn free<'a>(world: &'a mut Body<'_>, name: &str, pos: [f64; 3]) -> Body<'a> {
    let mut body = world.add_body().name(name).pos(pos);
    body.add_joint().name(name).kind(sys::mjJNT_FREE);
    body
}

fn ball() -> Data {
    let mut spec = Spec::new();
    floor(&mut spec);
    let mut world = spec.world();
    let mut ball = free(&mut world, "ball", [0.0, 0.0, 0.2]);
    let shape = ball.add_geom().kind(sys::mjGEOM_SPHERE);
    shape.size([0.1, 0.0, 0.0]).mass(2.0);
    Data::new(Arc::new(spec.compile().unwrap()))
}

#[test]
fn the_library_is_the_version_in_the_manifest() {
    let manifest = include_str!("../../sys/Cargo.toml");
    let version = manifest.split_once("[package.metadata.mujoco]").unwrap().1;
    assert_eq!(mujoco::version(), version.split('"').nth(1).unwrap());
    assert_eq!(unsafe { sys::mj_version() }, sys::mjVERSION_HEADER);
}

#[test]
fn a_ball_falls_and_the_floor_carries_it() {
    let mut data = ball();
    let id = data.model().name2id(sys::mjOBJ_BODY, "ball").unwrap();
    assert_eq!(data.model().id2name(sys::mjOBJ_BODY, id), Some("ball"));
    assert_eq!(data.model().name2id(sys::mjOBJ_BODY, "cube"), None);
    data.step();
    data.forward();
    assert!(data.contact().is_empty() && data.body_velocity(id, false)[5] < 0.0);
    for _ in 0..2000 {
        data.step();
    }
    assert!((data.xpos()[id][2] - 0.1).abs() < 0.01);
    assert_eq!(data.contact().len(), 1);
    assert!((data.contact_force(0)[0] - 2.0 * 9.81).abs() < 0.1);
    assert!((data.time() - 2001.0 * data.model().opt().timestep).abs() < 1e-9);
}

#[test]
fn data_goes_on_with_a_changed_copy_of_its_model() {
    let mut data = ball();
    let id = data.model().name2id(sys::mjOBJ_BODY, "ball").unwrap();
    let mut heavy = Model::clone(data.model());
    heavy.body_mass_mut()[id] = 5.0;
    assert_eq!(data.model().body_mass()[id], 2.0);
    data.swap_model(Arc::new(heavy));
    assert_eq!(data.model().body_mass()[id], 5.0);
    data.step();
}

#[test]
#[should_panic(expected = "other sizes")]
fn data_refuses_a_model_of_another_world() {
    ball().swap_model(Arc::new(Spec::new().compile().unwrap()));
}

/// MuJoCo before 4.0 misses a turned body whose shapes are off its centre when rays are cast together.
#[test]
fn rays_together_find_what_each_finds_alone() {
    let mut spec = Spec::new();
    let turned = [0.5f64.sqrt(), 0.0, 0.0, 0.5f64.sqrt()];
    let mut world = spec.world();
    let mut club = free(&mut world, "club", [2.0, 0.0, 0.0]).quat(turned);
    let head = club.add_geom().kind(sys::mjGEOM_SPHERE).mass(10.0);
    head.size([0.05, 0.0, 0.0]);
    let end = club.add_geom().kind(sys::mjGEOM_SPHERE).mass(0.1);
    end.size([0.1, 0.0, 0.0]).pos([1.0, 0.0, 0.0]);
    let mut data = Data::new(Arc::new(spec.compile().unwrap()));
    data.forward();
    let rays: Vec<[f64; 3]> = (0..60)
        .map(|i| (f64::from(i) * 0.02 - 0.2).sin_cos())
        .map(|(sin, cos)| [cos, sin, 0.0])
        .collect();
    let alone: Vec<_> = rays
        .iter()
        .map(|r| data.ray(&[0.0; 3], r, None).map(|(geom, _)| geom))
        .collect();
    assert!(alone.contains(&Some(0)) && alone.contains(&Some(1)));
    let together = data.multi_ray(&[0.0; 3], &rays, None, 10.0);
    let together: Vec<_> = together
        .iter()
        .map(|hit| hit.map(|(geom, _)| geom))
        .collect();
    assert_eq!(together, alone);
}

#[test]
fn mistakes_are_told() {
    let mut spec = Spec::new();
    spec.world()
        .add_body()
        .name("empty")
        .add_joint()
        .kind(sys::mjJNT_FREE);
    let Err(message) = spec.compile() else {
        panic!("a body without mass can't move")
    };
    assert!(message.contains("mass"), "{message}");
}

#[test]
fn a_world_is_written_as_xml() {
    let mut spec = Spec::new();
    for i in 0..2000 {
        free(&mut spec.world(), &format!("body {i}"), [0.0; 3])
            .add_geom()
            .kind(sys::mjGEOM_SPHERE)
            .size([0.1, 0.0, 0.0]);
    }
    spec.compile().unwrap();
    assert!(spec.to_xml().unwrap().contains("body 1999"));
}
