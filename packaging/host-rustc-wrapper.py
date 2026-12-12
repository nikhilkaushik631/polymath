#!/usr/bin/env python3
"""Strip only the Mac app/test executable and use the bounded local LLD recipe.

Opt in with RUSTC_WRAPPER="$PWD/packaging/host-rustc-wrapper.py". Dependency
libraries and non-Mac targets retain their normal compiler arguments.
"""
import os
from pathlib import Path
import platform
import subprocess
import sys


def value(arguments, flag):
    return arguments[arguments.index(flag) + 1] if flag in arguments else None


def main():
    compiler, *arguments = sys.argv[1:]
    crate = value(arguments, "--crate-name")
    host = {"arm64": "aarch64", "x86_64": "x86_64"}.get(platform.machine())
    target = f"{host}-apple-darwin"
    owned_executable = crate == "polymath" or (crate == "polymath_app" and "--test" in arguments)
    if platform.system() == "Darwin" and host and owned_executable and value(arguments, "--target") in (None, target):
        sysroot = Path(subprocess.check_output([compiler, "--print", "sysroot"], text=True).strip())
        linker = sysroot / "lib/rustlib" / target / "bin/rust-lld"
        if not linker.is_file():
            raise SystemExit("The opted-in bounded host build requires this Rust toolchain's rust-lld.")
        sdk = subprocess.check_output(["/usr/bin/xcrun", "--sdk", "macosx", "--show-sdk-path"], text=True).strip()
        # Discard debug/local symbols in the linker too, so it does not retain
        # a larger temporary symbol table until Rust's final strip step.
        arguments += ["-C", "strip=symbols", "-C", f"linker={linker}",
                      "-C", "linker-flavor=ld64.lld", "-C", "link-arg=--threads=1",
                      "-C", "link-arg=--read-workers=0", "-C", "link-arg=-syslibroot",
                      "-C", f"link-arg={sdk}", "-C", "link-arg=-S", "-C", "link-arg=-x"]
    os.execv(compiler, [compiler, *arguments])


if __name__ == "__main__":
    main()
