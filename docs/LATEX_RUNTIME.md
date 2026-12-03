# Offline LaTeX runtime packaging

The Mac application uses Tectonic 0.17.0, a native ARM64 executable plus a small
local ZIP of LaTeX support files. No full TeX Live installation is required.
This compiler is not included in the Android APK or the separate GPUI app.

## Provision once, then package offline

From the active Polymath checkout:

```sh
python3 packaging/latex-runtime.py prepare
python3 packaging/latex-runtime.py verify
```

Preparation explicitly downloads the pinned official compiler and public TeX
support files for a synthetic fixture; it never processes or uploads user files.
It writes `../../installers/tectonic/`. The official compiler archive is checked
against its published SHA-256 before extraction. Keep the runtime manifest,
resource inventory and notices with the executable and ZIP. `verify` and normal
app packaging do not download anything. Set `POLYMATH_TECTONIC_RUNTIME` to use
another prepared runtime directory; its manifest must pass the same checks.

The bundle script verifies the runtime inputs, then places the compiler at
`Contents/MacOS/PolymathTectonic`, signs it locally, and installs `resources.zip`
and the provenance manifest under `Contents/Resources/tectonic`. Signing changes
the executable's bytes, so the preparation manifest describes its original
upstream executable, not the signed copy. Notices go to
`Contents/Resources/licenses/tectonic`.

## Supported starter resources

The prepared ZIP contains `article` (10/11/12pt), `report` and `book` classes;
complete sized Computer Modern font families and Latin Modern OTF fonts; AMS
mathematics (`amsmath`, `amssymb`); `geometry`, `graphicx`, `xcolor`, `hyperref`,
`booktabs`, `longtable`, `array`, `enumitem`, `listings`, `fontspec` and `natbib`,
plus their loaded dependencies and format-building resources. Standard BibTeX
styles (`plain`, `alpha`, `abbrv`, `unsrt` and the three natbib variants) are
included. Biber, shell-escape helpers and arbitrary external font installations
are not bundled. This is not every CTAN
package. A document that requests an unbundled package reports a compiler error;
the application does not silently download it. Shell-escape-based packages are
not supported. Relative project inputs and standard PDF/image inclusion
remain subject to the app's compilation sandbox and its selected source folder.

## Runtime contract

Use the absolute input path, an explicit temporary output directory and:

```text
--untrusted --only-cached --color never --keep-logs --bundle <resources.zip>
```

Set `TECTONIC_UNTRUSTED_MODE=1` and `TECTONIC_CACHE_DIR` to a job-local cache.
`--untrusted` disables known-insecure engine features such as shell escape; it
is not a filesystem sandbox by itself. The application additionally confines
filesystem access and denies network access using its macOS sandbox profile.
Source files remain read-only; the app owns temporary PDFs, logs and format files.

The final runtime contains a 53,998,928-byte executable and 13,488,237-byte ZIP
with 985 support files. The 3 December validation built all five seeded
class/size variants offline from a clean format cache. Additional tests under
the app's actual sandbox compiled bare inline fractions/scripts/Greek in 1.153
seconds and a 12pt report with relative chapter and PNG inputs in 1.280 seconds;
both PDFs rendered and contained the expected text. See the
[runtime receipt](validation/latex-runtime-0.17.0.json).

The profile needs read access to the root directory itself (not its descendants)
for macOS 27 dyld initialization. An early attempt without that allowance aborted
before engine startup. Initial fixture-only warming also missed an inline math
font; provisioning now includes complete standard sized font families. These are
focused compatibility checks, not a full security audit. Approximately 80 MB of
preparation downloads/cache were removed after verification, while runtime,
notices, seed inputs and small receipts remain.

Official references: [installation](https://tectonic-typesetting.github.io/book/latest/installation/),
[compile flags and untrusted mode](https://tectonic-typesetting.github.io/book/latest/v2cli/compile.html).
