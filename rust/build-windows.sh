#!/bin/sh
set -e
cd "$(dirname "$0")"
if rustup target list --installed 2>/dev/null | grep -q x86_64-pc-windows-gnu; then
  cargo build --release --target x86_64-pc-windows-gnu
elif command -v rustc-1.97 >/dev/null 2>&1; then
  RUSTC=rustc-1.97 RUSTC_BOOTSTRAP=1 cargo-1.97 build --release -Z build-std=std,panic_abort,panic_unwind --target x86_64-pc-windows-gnu
else
  RUSTC_BOOTSTRAP=1 cargo build --release -Z build-std=std,panic_abort,panic_unwind --target x86_64-pc-windows-gnu
fi
ls -la target/x86_64-pc-windows-gnu/release/yt2vm.exe
