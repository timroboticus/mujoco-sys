#!/usr/bin/env python3
"""Writes the bindings from Google's headers: raw ones with bindgen, and safe access to every array of the model and
the data from the lists in mjxmacro.h. Needs clang, rustfmt, and `cargo install bindgen-cli` in the version below.

    scripts/generate.py            # of the version in sys/Cargo.toml
    scripts/generate.py --check    # fails if the committed files differ
"""

import argparse
import io
import re
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BINDGEN = "0.73.2"
TYPES = {"mjtNum": "f64", "float": "f32", "int": "i32", "mjtByte": "u8", "char": "c_char"}
FLOATS = ("mjtNum", "float")


def run(*command: str, text: str | None = None) -> str:
    return subprocess.run(command, input=text, capture_output=True, text=True, check=True).stdout


def headers(version: str, folder: Path) -> Path:
    url = f"https://github.com/google-deepmind/mujoco/archive/refs/tags/{version}.tar.gz"
    with urllib.request.urlopen(url) as file, tarfile.open(fileobj=io.BytesIO(file.read())) as tar:
        wanted = [m for m in tar.getmembers() if "/include/mujoco/" in m.name]
        tar.extractall(folder, members=wanted, filter="data")
    return folder / f"mujoco-{version}" / "include"


def raw(include: Path) -> str:
    if (has := run("bindgen", "--version").split()[-1]) != BINDGEN:
        raise SystemExit(f"bindgen {BINDGEN} is needed, not {has}")
    code = run(
        "bindgen", str(include / "mujoco/mujoco.h"), "--allowlist-item", "mj.*", "--no-prepend-enum-name",
        "--default-macro-constant-type", "signed", "--no-doc-comments", "--use-core", "--rust-edition", "2024",
        "--rust-target", "1.85", "--", f"-I{include}",
    )  # fmt: skip
    # C gives enums without negative values another sign on Windows than elsewhere. The fields that hold them are ints.
    return re.sub(r"(pub type mjt?\w+ = ::core::ffi::)c_uint;", r"\1c_int;", code)


def listed(include: Path, macro: str) -> list[list[str]]:
    source = f"""#include <mujoco/mujoco.h>
#include <mujoco/mjxmacro.h>
#undef MJ_M
#undef MJ_D
#define MJ_M(n) n
#define MJ_D(n) @d.n
#define X(...) ROW(__VA_ARGS__)
#define XNV X
{macro}
"""
    out = run("clang", "-E", "-P", "-x", "c", f"-I{include}", "-", text=source)
    return [[p.strip() for p in row.split(",")] for row in re.findall(r"ROW\(([^)]*)\)", out)]


def size(expression: str, sizes: set[str]) -> str:
    """The length that a list gives, such as `nkey` or `nmocap*3`, in Rust."""
    expression = expression.replace("@", "").replace(" ", "")
    return "*".join(
        f"self.raw().{p[2:]} as usize" if p.startswith("d.") else (f"model.{p} as usize" if p in sizes else p)
        for p in expression.split("*")
    ).replace("*", " * ")


def getters(rows: list[list[str]], sizes: set[str], data: bool) -> str:
    out = []
    for kind, name, rows_, columns in rows:
        rust = TYPES.get(kind, f"sys::{kind}")
        if kind in ("uintptr_t", "uint64_t"):
            rust = "usize" if kind == "uintptr_t" else "u64"
        length = size(rows_, sizes)
        if columns.startswith("mj"):
            columns = f"sys::{columns} as usize"
            rust = f"[{rust}; {columns}]"
        elif columns.isdigit():
            rust = rust if columns == "1" else f"[{rust}; {columns}]"
        else:
            length += f" * {size(columns, sizes)}"
        model = "let model = self.model().raw(); " if data else "let model = self.raw(); "
        model = model if "model." in length else ""
        out.append(
            f"pub fn {name}(&self) -> &[{rust}] {{ {model}unsafe {{ slice(self.raw().{name}.cast(), {length}) }} }}"
        )
        if "@" in rows_:
            continue
        # A wrong index or kind would make MuJoCo read elsewhere, a wrong number would not.
        safe = kind in FLOATS
        doc = "" if safe else "/// # Safety\n/// MuJoCo trusts these: they must stay valid for the model.\n"
        out.append(
            f"{doc}pub {'' if safe else 'unsafe '}fn {name}_mut(&mut self) -> &mut [{rust}] "
            f"{{ {model}let n = {length}; unsafe {{ slice_mut(self.raw_mut().{name}.cast(), n) }} }}"
        )
    return "\n".join(out)


def width(columns: str) -> str:
    return columns if columns.isdigit() else f"sys::{columns} as usize" if columns.startswith("mjN") else "0"


def arrays(include: Path) -> str:
    counts = [row[0] for row in listed(include, "MJMODEL_SIZES")]
    sizes = set(counts)
    model = listed(include, "MJMODEL_POINTERS")
    data = listed(include, "MJDATA_POINTERS") + listed(include, "MJDATA_ARENA_POINTERS")
    table = "\n".join(f'("{name}", "{rows}", {width(columns)}),' for _, name, rows, columns in model)
    plain = "\n".join(f"pub fn {n}(&self) -> usize {{ self.raw().{n} as usize }}" for n in counts)
    return f"""// Written by scripts/generate.py. Don't edit.
#![allow(clippy::missing_safety_doc, clippy::unnecessary_cast, non_snake_case)]

use std::ffi::c_char;

use crate::{{Data, Model, slice, slice_mut, sys}};

/// Every array of a model: its name, what it has rows for, and how many numbers a row has (0 if the model says so).
pub const MODEL_ARRAYS: &[(&str, &str, usize)] = &[
{table}
];

impl Model {{
/// Every count that an array's length or place depends on.
pub(crate) fn sizes(&self) -> [i64; {len(counts)}] {{ let model = self.raw(); [{", ".join(f"model.{n} as i64" for n in counts)}] }}
{plain}
{getters(model, sizes, data=False)}
}}

impl Data {{
{getters(data, sizes, data=True)}
}}
"""


PARTS = (
    "Body",
    "Joint",
    "Geom",
    "Site",
    "Mesh",
    "HField",
    "Pair",
    "Exclude",
    "Tendon",
    "Actuator",
    "Sensor",
    "Compiler",
)
VECTORS = {
    "mjFloatVec": ("f32", "mjs_setFloat"),
    "mjIntVec": ("i32", "mjs_setInt"),
    "mjDoubleVec": ("f64", "mjs_setDouble"),
}


def setters(bindings: str) -> str:
    out = []
    for part in PARTS:
        body = re.search(rf"pub struct mjs{part}_ \{{(.*?)\n\}}", bindings, re.S)
        assert body, part
        methods = []
        for field, kind in re.findall(r"pub (\w+): ([^,]+),", body[1]):
            name = {"type_": "kind", "ref_": "reference"}.get(field, field)
            kind = kind.replace("::core::ffi::c_int", "i32").replace("::core::ffi::c_char", "std::ffi::c_char")
            kind = re.sub(r"(\d)usize", r"\1", kind).replace("mjtNum", "f64")
            pointed = kind.removeprefix("*mut ")
            if pointed == "mjString":
                value, body_ = (
                    "&str",
                    f"let value = text({name}); unsafe {{ sys::mjs_setString((*self.raw()).{field}, value.as_ptr()) }}",
                )
            elif pointed in VECTORS:
                rust, call = VECTORS[pointed]
                value = f"&[{rust}]"
                body_ = f"unsafe {{ sys::{call}((*self.raw()).{field}, {name}.as_ptr(), {name}.len() as i32) }}"
            elif kind.startswith(("*", "mjsOrientation", "mjsPlugin", "mjLROpt")):
                continue
            else:
                value = re.sub(r"\b(mj\w+)", r"sys::\1", kind)
                body_ = f"unsafe {{ (*self.raw()).{field} = {name} }}"
            methods.append(f"pub fn {name}(self, {name}: {value}) -> Self {{ {body_}; self }}")
        out.append(f"impl {part}<'_> {{\n" + "\n".join(methods) + "\n}")
    return "// Written by scripts/generate.py. Don't edit.\n\nuse super::*;\n\n" + "\n\n".join(out)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    parser.add_argument("--check", action="store_true")
    check = parser.parse_args().check
    manifest = tomllib.loads((ROOT / "sys/Cargo.toml").read_text())
    version = manifest["package"]["metadata"]["mujoco"]["version"]
    with tempfile.TemporaryDirectory() as folder:
        include = headers(version, Path(folder))
        bindings = raw(include)
        made = {
            "sys/src/bindings.rs": bindings,
            "mujoco/src/arrays.rs": arrays(include),
            "mujoco/src/spec/setters.rs": setters(bindings),
        }
    for name, code in made.items():
        code = run("rustfmt", "--edition", "2024", "--emit", "stdout", text=code)
        file = ROOT / name
        if not check:
            file.write_text(code)
        elif file.read_text() != code:
            sys.exit(f"{name} is not what MuJoCo {version} gives: run scripts/generate.py")


if __name__ == "__main__":
    main()
