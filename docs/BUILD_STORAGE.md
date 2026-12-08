# Build storage on this Mac

Last updated: 9 December 2026.

## Current layout

The repository still uses `../../reader/target` as its shared Cargo cache.
That path now links to `/Volumes/PolymathBuildCache/polymath/reader-target`;
its `debug` directory links to the adjacent `debug-cache`. Contents, timestamps,
permissions and symbolic links were preserved; checksums and a cached test
executable were verified before deleting the internal original.

The complete 151-tool fixture suite and 51 regression tests then passed using
the original shared path. Both debug and release cache backups were removed
from internal storage after verification. Do not move a cache while Cargo or
rustc is using it. No global Cargo configuration, application installation or
user document location was changed.

## External storage

The selected SSD folder contains:

```text
/Volumes/Nik's SSD/poly/Polymath Build Cache/PolymathBuildCache.sparsebundle
```

The SSD uses ExFAT. The growable APFS image supplies symbolic links and executable
permissions needed by native build dependencies. Its 100 GiB limit is a ceiling,
not preallocated disk usage. It mounts at `/Volumes/PolymathBuildCache`.

After reconnecting the SSD, mount the existing image before building:

```sh
hdiutil attach -nobrowse -mountpoint /Volumes/PolymathBuildCache \
  "/Volumes/Nik's SSD/poly/Polymath Build Cache/PolymathBuildCache.sparsebundle"
```

If the volume is already mounted, use it as-is. Do not create another image or
replace a dangling cache link with a new internal directory. macOS may require
removable-volume access or selection through the normal folder picker.

## Checks and cleanup

```sh
readlink ../../reader/target
df -h . /Volumes/PolymathBuildCache
du -sh /Volumes/PolymathBuildCache/polymath/debug-cache \
  /Volumes/PolymathBuildCache/polymath/reader-target
```

Keep one Cargo build running at a time with `CARGO_BUILD_JOBS=1`. Keep the shared
cache between changes; remove obsolete test executables and duplicate packaging
outputs after validation. The relocation receipt is stored beside the SSD cache
as `migration-receipt.json` and `debug-migration-receipt.json`.

`packaging/build-path.py` preserves the configured cache path instead of resolving
it to the SSD mount. It reports an unavailable cache if the image is not mounted,
so packaging does not silently start a replacement internal cache.
The verification, Android and Windows shell scripts propagate that failure before
invoking Cargo. A temporary dangling-cache fixture confirmed the verification
script stops without creating a replacement directory.

Stop builds and cache users before unmounting the image or ejecting the SSD.
Installed Polymath applications do not depend on this build cache.
