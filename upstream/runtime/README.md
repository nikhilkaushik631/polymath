# Optional macOS voice runtime

`voicebox-lean-requirements.freeze.txt` is the accepted lean runtime’s exact Python package freeze (SHA-256 `742c032351efd4b67434de85144a6505acbb8c9790e33c20c59a293aa87a63c1`). It contains package versions and two public GitHub dependencies pinned to full commits; no local paths, authentication, models, voices or binaries. The source pin and four local backend changes are in the parent manifest and Voicebox patch.

After upstream bootstrap, an existing Python 3.12 interpreter and adequate disk space are required. Building this optional ARM64 macOS runtime installs dependencies and runs PyInstaller:

```sh
POLYMATH_VOICEBOX_PYTHON=/path/to/python3.12 \
POLYMATH_VOICEBOX_LOCK="$PWD/upstream/runtime/voicebox-lean-requirements.freeze.txt" \
./packaging/voicebox-build.sh
```

This is separate from source reconstruction. See `docs/MIGRATION_PACKAGING.md` for verification, notices and promotion. The installer also needs the documented speech/Pocket runtime and model inputs; bootstrap does not download any of them. A fresh rebuild may have a different executable checksum and must pass validation before updating the bundle’s explicit runtime override/checksum.
