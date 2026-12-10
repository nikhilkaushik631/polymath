#!/usr/bin/env python3
"""Stage a signed macOS bundle without an unguarded full payload copy.

Darwin copyfile(3) COPYFILE_CLONE_FORCE fails rather than copying when cloning
is unsupported. cp -c silently falls back, so it cannot enforce our disk gate.
Constants below are from the macOS SDK copyfile.h. No hard links are created.
"""
from __future__ import annotations

import argparse
import ctypes
import errno
from functools import lru_cache
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import sys

METADATA = (1 << 0) | (1 << 1) | (1 << 2)  # ACL, STAT, XATTR
ALL = METADATA | (1 << 3)
EXCL = 1 << 17
NOFOLLOW = (1 << 18) | (1 << 19)
CLONE_FORCE = 1 << 25
RESERVE_BYTES = 9 * 1024**3 // 2
UNSUPPORTED = {errno.EXDEV, errno.ENOTSUP, errno.ENOSYS}


@lru_cache(maxsize=1)
def system_library():
    if sys.platform != "darwin":
        raise OSError(errno.ENOSYS, "macOS copyfile is unavailable")
    return ctypes.CDLL("/usr/lib/libSystem.B.dylib", use_errno=True)


def native_copy(source: Path, destination: Path, flags: int) -> None:
    libc = system_library()
    copyfile = libc.copyfile
    copyfile.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_void_p,
                         ctypes.c_uint32]
    copyfile.restype = ctypes.c_int
    if copyfile(os.fsencode(source), os.fsencode(destination), None, flags):
        code = ctypes.get_errno()
        raise OSError(code, os.strerror(code), str(source))


def attribute_bytes(path: Path) -> int:
    """Count xattr/resource-fork lengths without reading their values.

    Python's os xattr API is Linux-only on this interpreter. Darwin signatures
    include position/options; XATTR_NOFOLLOW=1 preserves symlink boundaries.
    """
    libc = system_library()
    listing = libc.listxattr
    listing.argtypes = [ctypes.c_char_p, ctypes.c_void_p, ctypes.c_size_t, ctypes.c_int]
    listing.restype = ctypes.c_ssize_t
    getter = libc.getxattr
    getter.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_void_p,
                       ctypes.c_size_t, ctypes.c_uint32, ctypes.c_int]
    getter.restype = ctypes.c_ssize_t
    encoded = os.fsencode(path)
    size = listing(encoded, None, 0, 1)
    if size < 0:
        raise OSError(ctypes.get_errno(), "Cannot list bundle attributes", str(path))
    if size > 4 * 1024**2:
        raise ValueError("Bundle attribute name list is too large")
    if not size:
        return 0
    names = ctypes.create_string_buffer(size)
    actual = listing(encoded, names, size, 1)
    if actual < 0:
        raise OSError(ctypes.get_errno(), "Bundle attributes changed during inspection", str(path))
    total = 0
    for name in names.raw[:actual].split(b"\0"):
        if name:
            length = getter(encoded, name, None, 0, 0, 1)
            if length < 0:
                raise OSError(ctypes.get_errno(), "Cannot size bundle attribute", str(path))
            total += length
    return total


def inventory(source: Path) -> tuple[list[tuple[Path, os.stat_result]], int]:
    entries: list[tuple[Path, os.stat_result]] = []
    payload = 0
    pending = [Path(".")]
    while pending:
        relative = pending.pop()
        path = source / relative
        info = path.lstat()
        if not (stat.S_ISREG(info.st_mode) or stat.S_ISDIR(info.st_mode)
                or stat.S_ISLNK(info.st_mode)):
            raise ValueError(f"Unsupported bundle file type: {relative}")
        if info.st_mode & (stat.S_ISUID | stat.S_ISGID):
            raise ValueError(f"Privileged bundle mode is not supported: {relative}")
        # Immutable/append-only source flags would impede owned staging cleanup.
        if getattr(info, "st_flags", 0) & 0x00060006:
            raise ValueError(f"Immutable/append-only bundle entry: {relative}")
        entries.append((relative, info))
        if len(entries) > 100_000:
            raise ValueError("Bundle exceeds 100,000 entries")
        if stat.S_ISREG(info.st_mode):
            payload += info.st_size
        # Resource forks and extended attributes occupy space independently.
        payload += attribute_bytes(path)
        if payload > 64 * 1024**3:
            raise ValueError("Bundle exceeds the 64 GiB staging limit")
        if stat.S_ISDIR(info.st_mode):
            pending.extend(relative / name for name in sorted(os.listdir(path), reverse=True))
    return entries, payload


def assert_unchanged(source: Path, entries: list[tuple[Path, os.stat_result]],
                     payload: int) -> None:
    def identity(info):
        return (info.st_dev, info.st_ino, info.st_mode, info.st_size,
                info.st_mtime_ns, info.st_ctime_ns, info.st_uid, info.st_gid,
                getattr(info, "st_flags", 0))
    current, current_payload = inventory(source)
    before = [(str(path), identity(info)) for path, info in entries]
    after = [(str(path), identity(info)) for path, info in current]
    if before != after or payload != current_payload:
        raise RuntimeError("Source bundle changed during staging; keep it frozen and retry")


def remove_owned_tree(destination: Path) -> None:
    """Remove only the caller's disposable stage; never traverse a symlink.

    Copied directory modes/ACLs may prohibit deletion. Strip ACLs and grant owner
    access on the private copy before traversing, leaving the source untouched.
    """
    if not os.path.lexists(destination):
        return
    libc = system_library()
    init, apply, free = libc.acl_init, libc.acl_set_link_np, libc.acl_free
    init.argtypes, init.restype = [ctypes.c_int], ctypes.c_void_p
    apply.argtypes, apply.restype = [ctypes.c_char_p, ctypes.c_int, ctypes.c_void_p], ctypes.c_int
    free.argtypes, free.restype = [ctypes.c_void_p], ctypes.c_int
    empty = init(0)
    if not empty:
        raise OSError(ctypes.get_errno(), "Cannot prepare staging ACL cleanup")
    directories = []
    pending = [destination]
    try:
        while pending:
            path = pending.pop()
            info = path.lstat()
            if apply(os.fsencode(path), 0x100, empty):  # ACL_TYPE_EXTENDED, no-follow API
                code = ctypes.get_errno()
                if code != errno.ENOTSUP:
                    raise OSError(code, "Cannot clear owned staging ACL", str(path))
            if stat.S_ISDIR(info.st_mode):
                os.chmod(path, stat.S_IMODE(info.st_mode) | 0o700, follow_symlinks=False)
                directories.append(path)
                pending.extend(path / name for name in os.listdir(path))
            else:
                path.unlink()
        for path in reversed(directories):
            path.rmdir()
    finally:
        free(empty)


def require_space(parent: Path, payload: int, entries: int,
                  reserve: int, full_copy: bool) -> int:
    # Keep reserve plus a conservative uncompressed DMG allowance. Additional
    # metadata/filesystem overhead is charged even when file data is cloned.
    required = reserve + payload + 128 * 1024**2 + entries * 16_384
    if full_copy:
        required += payload
    available = shutil.disk_usage(parent).free
    if available < required:
        method = "full-copy fallback" if full_copy else "clone staging"
        raise RuntimeError(f"Insufficient free space for {method}: need {required} "
                           f"bytes, have {available}; {reserve} bytes reserved")
    return required


def clone_tree(source: Path, destination: Path,
               entries: list[tuple[Path, os.stat_result]]) -> None:
    for relative, info in entries:
        src, dst = source / relative, destination / relative
        if stat.S_ISDIR(info.st_mode):
            if relative != Path("."):
                dst.mkdir(mode=0o700)
        elif stat.S_ISREG(info.st_mode):
            native_copy(src, dst, CLONE_FORCE | METADATA | NOFOLLOW | EXCL)
            if src.stat().st_ino == dst.stat().st_ino and src.stat().st_dev == dst.stat().st_dev:
                raise RuntimeError("Staging must not hard-link source files")
        else:
            # Native no-follow copy preserves the link itself, including metadata;
            # it never copies the external target's payload.
            native_copy(src, dst, ALL | NOFOLLOW | EXCL)
    # Preserve directory modes, ACLs, timestamps and xattrs after creating children.
    for relative, info in reversed(entries):
        if stat.S_ISDIR(info.st_mode):
            native_copy(source / relative, destination / relative, METADATA | NOFOLLOW)


def stage(source: Path, destination: Path, reserve: int = RESERVE_BYTES) -> dict:
    if reserve < 0:
        raise ValueError("Reserve must not be negative")
    if source.is_symlink() or not source.is_dir():
        raise ValueError("Source must be a real bundle directory")
    source = source.resolve()
    parent = destination.parent.resolve(strict=True)
    destination = parent / destination.name
    if destination == source or destination.is_relative_to(source):
        raise ValueError("Staging must be outside the source bundle")
    if os.path.lexists(destination):
        raise FileExistsError(f"Staging destination already exists: {destination}")
    entries, payload = inventory(source)
    required = require_space(parent, payload, len(entries), reserve, False)
    destination.mkdir(mode=0o700)
    method, fallback_errno = "clone", None
    try:
        try:
            clone_tree(source, destination, entries)
        except OSError as error:
            if error.errno not in UNSUPPORTED:
                raise
            # Remove only our own incomplete tree before considering a full copy.
            remove_owned_tree(destination)
            assert_unchanged(source, entries, payload)
            required = require_space(parent, payload, len(entries), reserve, True)
            method, fallback_errno = "copy", error.errno
            subprocess.run(["/usr/bin/ditto", "--rsrc", "--extattr", "--acl",
                            str(source), str(destination)], check=True)
        assert_unchanged(source, entries, payload)
        return {"method": method, "fallback_errno": fallback_errno,
                "payload_bytes": payload, "entries": len(entries),
                "required_free_bytes": required, "reserve_bytes": reserve}
    except BaseException:
        if destination.is_dir() and not destination.is_symlink():
            remove_owned_tree(destination)
        raise


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path, nargs="?")
    parser.add_argument("destination", type=Path, nargs="?")
    parser.add_argument("--cleanup", type=Path,
                        help="Remove the caller-owned disposable stage without following links")
    args = parser.parse_args()
    if args.cleanup and (args.source or args.destination):
        parser.error("--cleanup cannot be combined with source/destination")
    if not args.cleanup and not (args.source and args.destination):
        parser.error("source and destination are required")
    try:
        if args.cleanup:
            remove_owned_tree(args.cleanup)
        else:
            print(json.dumps(stage(args.source, args.destination)))
    except (OSError, ValueError, RuntimeError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"DMG staging failed: {error}\n")


if __name__ == "__main__":
    main()
