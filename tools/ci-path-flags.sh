#!/bin/sh
# Keeps the build machine's paths out of the binaries: Rust gets --remap-path-prefix for the
# checkout, CARGO_HOME and RUSTUP_HOME; C code (QuickJS and other cc builds) gets /d1trimfile
# (MSVC) or -ffile-prefix-map (clang). Writes the variables to $GITHUB_ENV, or prints them.
#   sh tools/ci-path-flags.sh
set -eu
src=$(pwd)
cargo_home=${CARGO_HOME:-$HOME/.cargo}
rustup_home=${RUSTUP_HOME:-$HOME/.rustup}
case "$(uname -s)" in
  MINGW*|MSYS*|CYGWIN*)
    src=$(cygpath -w "$src"); cargo_home=$(cygpath -w "$cargo_home"); rustup_home=$(cygpath -w "$rustup_home")
    cflags="/d1trimfile:$src\\ /d1trimfile:$cargo_home\\"
    ;;
  *)
    cflags="-ffile-prefix-map=$src=. -ffile-prefix-map=$cargo_home=/cargo"
    ;;
esac
rustflags="--remap-path-prefix=$src=. --remap-path-prefix=$cargo_home=/cargo --remap-path-prefix=$rustup_home=/rustup"
out=${GITHUB_ENV:-/dev/stdout}
{
  echo "RUSTFLAGS=$rustflags"
  # HOST_/TARGET_ variants: some build scripts (rquickjs-sys) overwrite CFLAGS itself; cc adds these on top.
  echo "HOST_CFLAGS=$cflags"
  echo "TARGET_CFLAGS=$cflags"
  echo "HOST_CXXFLAGS=$cflags"
  echo "TARGET_CXXFLAGS=$cflags"
} >> "$out"
