#!/usr/bin/env bash
# Builds the JavaScript and Python example mods. Linux x86_64 with glibc 2.39 or newer only.
# The compilers are downloaded into .tools/ of the project: nothing is installed in the system.
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
tools="$root/.tools"
github=https://github.com

binaryen=version_134.a
binaryen_file="binaryen-$binaryen-x86_64-linux.tar.gz"
js_file=extism-js-x86_64-linux-v1.7.0.gz
py_file=extism-py-x86_64-linux-v0.1.5.tar.gz

fetch() { # url sha256
  local file="$tools/dl/${1##*/}"
  [ -f "$file" ] || curl -sSfL -o "$file" "$1"
  echo "$2  $file" | sha256sum -c --quiet -
}

mkdir -p "$tools/dl"
fetch "$github/WebAssembly/binaryen/releases/download/$binaryen/$binaryen_file" \
  1d36402f83ccef82f7d53ed5cc4a1f55b73b4e9e141e469397cdcdc33d46f6dd
fetch "$github/extism/js-pdk/releases/download/v1.7.0/$js_file" \
  63b72da2f5e88655522dc21477de549f238a2f40546a69ce4e0fce7e78654035
fetch "$github/extism/python-pdk/releases/download/v0.1.5/$py_file" \
  24fa8a4a2f2fe25e3a95a4dc1dbd10a4c30e97697102fec45c59bfc743b2d9d4

tar -xzf "$tools/dl/$binaryen_file" -C "$tools"
tar -xzf "$tools/dl/$py_file" -C "$tools"
gunzip -c "$tools/dl/$js_file" > "$tools/extism-js"
chmod +x "$tools/extism-js"
export PATH="$tools/binaryen-$binaryen/bin:$PATH"

# The Python compiler copies the environment of whoever builds into the plugin, secrets included.
# Both compilers therefore get a nearly empty one, with no path of the person who builds.
build_home="$(mktemp -d)"
trap 'rm -rf "$build_home"' EXIT
# A link, so that not even the folder of the compilers names the person.
ln -s "$tools" "$build_home/tools"
clean() {
  env -i HOME="$build_home" PATH="$build_home/tools/binaryen-$binaryen/bin:/usr/bin:/bin" \
    EXTISM_PYTHON_WASI_DEPS_DIR="$build_home/tools/extism-py/share/extism-py" "$@"
}

cd "$root/examples/mods/contador"
clean "$build_home/tools/extism-js" plugin.js -i plugin.d.ts -o plugin.wasm

cd "$root/examples/mods/pausa"
clean "$build_home/tools/extism-py/bin/extism-py" plugin.py -o plugin.wasm
