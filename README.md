# mujoco-sys

[MuJoCo](https://mujoco.org) for Rust, straight on Google's C API. Needs nothing installed: a static library built
from Google's source is downloaded and linked.

Not an official Google product.

## Public API

Everything other modules and users may rely on. If it's not listed here, it's internal.

- **`mujoco`**, the safe crate. Names are MuJoCo's, so its
  [documentation](https://mujoco.readthedocs.io/en/stable/APIreference/index.html) is this crate's too:
  - `Spec`: describes a world. `world()`, `body(name)`, `add_mesh/hfield/pair/exclude/tendon/actuator/sensor()`,
    `option()`, `compiler()`, `compile() -> Result<Model, String>`, `to_xml()`. The parts (`spec::Body`, `Geom`, `Joint`, ...)
    have a setter per field of their C struct, under its name; `kind` stands for `type`.
  - `Model`: what a spec compiles into. Every array as a slice (`body_mass()`, `geom_size()`), every count (`nbody()`),
    `opt()`, `name2id`, `id2name`. Clone one, change the copy (`body_mass_mut()`), and give it to its data.
  - `Data`: the state of a model. Every array as a slice, `step`, `forward`, `contact()`, `contact_force`, `body_velocity`,
    `geom_distance`, `apply_ft`, `rne_post_constraint`, `ray`, `multi_ray`, `swap_model`.
  - `MODEL_ARRAYS`: every array of a model with what it has rows for and how wide they are, to check code that copies them.
  - `sys`: the raw bindings, for the rest. Kinds are its constants, such as `sys::mjGEOM_BOX`; other numbers are not checked.
- **`mujoco-sys`**, the raw bindings. `cargo metadata` has MuJoCo's version at `metadata.mujoco.version` of this package.
- Environment variables, for your own library instead of the downloaded one:
  - `MUJOCO_STATIC_DIR`: the folder with `libmujoco.a` (`mujoco.lib` on Windows).
  - `MUJOCO_DYNAMIC_DIR`: the folder with Google's shared library (on Windows its `lib/`). The program then has to find it when it
    runs. This is the way for targets without a static one, such as `x86_64-pc-windows-gnu`.

Static libraries: Linux on x86-64 (with AVX) and arm64, glibc 2.35 or newer; macOS on Apple silicon; Windows with MSVC.

## Usage

```toml
[dependencies]
mujoco = { git = "https://github.com/timroboticus/mujoco-sys", tag = "v0.2.0" }
```

```rust
use std::sync::Arc;
use mujoco::{Data, Spec, sys};

let mut spec = Spec::new();
spec.world().add_geom().kind(sys::mjGEOM_PLANE).size([5.0, 5.0, 0.1]);
let mut world = spec.world();
let mut ball = world.add_body().name("ball").pos([0.0, 0.0, 1.0]);
ball.add_joint().kind(sys::mjJNT_FREE);
ball.add_geom().kind(sys::mjGEOM_SPHERE).size([0.1, 0.0, 0.0]);

let model = Arc::new(spec.compile()?);
let ball = model.name2id(sys::mjOBJ_BODY, "ball").unwrap();
let mut data = Data::new(model);
for _ in 0..1000 {
    data.step();
}
println!("{:?}", data.xpos()[ball]);
```

## A new MuJoCo

Change the version in `sys/Cargo.toml`, on a branch; Renovate proposes it. The `library` workflow builds the libraries,
publishes them as release `mujoco-VERSION-BUILD`, and commits their checksums and the new bindings.

## Development

```sh
go-task check          # fmt, clippy, tests
scripts/generate.py    # the bindings again, from Google's headers; --check only compares
```

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. MuJoCo itself is Google's, under Apache-2.0; its licence and
those of what it contains are in every library archive.
