#!/usr/bin/env bash
# Builds Google's MuJoCo as a static library: build-library.sh VERSION TARGET OUT_DIR
# Writes OUT_DIR/mujoco-VERSION-TARGET.tar.gz with lib/, include/ and MuJoCo's licences.
set -euo pipefail
version=$1 target=$2 out=$(mkdir -p "$3" && cd "$3" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
name=mujoco-$version-$target
mkdir -p "$work/$name/lib" "$out"

curl -fsSL "https://github.com/google-deepmind/mujoco/archive/refs/tags/$version.tar.gz" | tar xz -C "$work"
source=$work/mujoco-$version
flags=(-DCMAKE_BUILD_TYPE=Release -DCMAKE_POSITION_INDEPENDENT_CODE=ON
  -DMUJOCO_BUILD_EXAMPLES=OFF -DMUJOCO_BUILD_SIMULATE=OFF -DMUJOCO_BUILD_TESTS=OFF
  -DMUJOCO_TEST_PYTHON_UTIL=OFF)
case $target in
  *linux*) flags+=(-G Ninja -DCMAKE_C_COMPILER=clang-20 -DCMAKE_CXX_COMPILER=clang++-20
    -DCMAKE_CXX_FLAGS=-Wno-deprecated-declarations) ;;
  *darwin*) flags+=(-G Ninja -DCMAKE_C_COMPILER=clang -DCMAKE_CXX_COMPILER=clang++ -DMUJOCO_ENABLE_LTO=OFF) ;;
  *) flags+=(-DMUJOCO_ENABLE_LTO=OFF) ;;
esac
cmake -S "$source" -B "$work/build" "${flags[@]}"
cmake --build "$work/build" --config Release --target mujoco --parallel "${JOBS:-$(nproc 2>/dev/null || echo 4)}"

# Google's build links a shared library, and nothing else. What it is made of makes the static one.
lib=$work/$name/lib
cd "$work/build"
# lodepng is the one dependency that Google doesn't make an archive of.
IFS=$'\n' # the Mac's Bash has no mapfile
objects=($(find . \( -path '*/mujoco.dir/*' -o -path '*/lodepng.dir/*' \) \( -name '*.o' -o -name '*.obj' \)))
parts=($(find . -name '*.a' -o -name '*.lib' ! -name mujoco.lib ! -name lodepng.lib))
case $target in
  *linux*)
    # One object with the C++ runtime inside and only MuJoCo's functions visible: programs need no C++ library, and
    # one with another C++ runtime, such as a wheel linked by Zig, can't mix the two up. Without groups: of a group that
    # another C++ library has too, a linker keeps one, and it may drop ours, which only we can refer to.
    # Optimised as a whole first, with the compiler that Google uses: a step takes a fifth less time.
    clang++-20 -r -nostdlib -fuse-ld=lld -flto -O3 -o "$work/optimised.o" "${objects[@]}" "${parts[@]}"
    ld -r --force-group-allocation -o "$work/all.o" "$work/optimised.o" --start-group \
      "$(clang++-20 -print-file-name=libstdc++.a)" "$(clang++-20 -print-file-name=libgcc_eh.a)" \
      "$(clang++-20 -print-file-name=libgcc.a)" --end-group
    nm --defined-only -g "$work/all.o" | awk '$3 ~ /^mj[^.]*$/ {print $3}' | sort -u > "$work/public"
    objcopy --keep-global-symbols="$work/public" "$work/all.o" "$work/mujoco.o"
    objcopy --strip-debug "$work/mujoco.o"
    ar rcs "$lib/libmujoco.a" "$work/mujoco.o"
    ;;
  *darwin*)
    libtool -static -o "$lib/libmujoco.a" "${objects[@]}" "${parts[@]}"
    ;;
  *windows-msvc)
    printf '"%s"\n' "${objects[@]}" "${parts[@]}" > all.txt
    MSYS_NO_PATHCONV=1 lib.exe /NOLOGO /OUT:all.lib @all.txt
    mv all.lib "$lib/mujoco.lib"
    ;;
esac
cp -r "$source/include" "$source/LICENSE" "$work/$name/"
# Only Google's own binaries come with it.
curl -fsSL "https://github.com/google-deepmind/mujoco/releases/download/$version/mujoco-$version-linux-x86_64.tar.gz" |
  tar xzO "mujoco-$version/THIRD_PARTY_NOTICES" > "$work/$name/THIRD_PARTY_NOTICES"
tar czf "$out/$name.tar.gz" -C "$work" "$name"
echo "$out/$name.tar.gz"
