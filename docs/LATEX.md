# LaTeX source and PDF preview

The macOS egui app can explicitly compile a saved `.tex`, `.latex` or `.ltx`
file with its bundled Tectonic runtime, then display the generated PDF in Reader.
Opening source remains read-only and does not run the compiler automatically.
This is a compile-and-preview workflow, not a live LaTeX source editor.

## Compile a document

1. Open the main LaTeX file in Polymath. Keep referenced chapters, images and
   bibliography files inside the same project folder or its subfolders.
2. Choose **Compile PDF** in the LaTeX source bar. Compilation runs in the
   background; **Cancel** stops the current build.
3. On a wide Mac window, a successful build shows the source and fitted PDF side
   by side. In a narrow window, the PDF opens as a Reader tab. **Show PDF** returns
   to the latest result.
4. Choose **Save PDF** to save a copy using the native save dialog. Compilation
   itself does not write a PDF beside the source.
5. Edit and save the source in your preferred text editor, then choose
   **Compile PDF** again. Polymath reloads the saved source and replaces the prior
   clean preview. It preserves any deliberately edited PDF as a separate tab.

If you switch to another document or workspace during compilation, completion
leaves that view in place. Return to the source and choose **Show PDF**. A failed
build keeps the source and any earlier preview; expand **Compiler output** for
errors, missing resources or warnings. A prior successful PDF is not proof that
later source compiled successfully.

## Local runtime and limits

The package includes Tectonic 0.17.0 for Apple Silicon and a compact local TeX
resource bundle. It covers a seeded set of common packages, including article,
AMS math, geometry, graphics, color, hyperlinks, tables, lists and code listings.
It is not the full TeX Live package collection. A missing package or font produces
an error; ordinary compilation never downloads resources or sends documents to a
service. Packages requiring external executables or shell escape are unavailable.

The compiler uses Tectonic's untrusted mode and macOS process confinement. It can
read the selected main file's folder and its descendants, the bundled runtime and
required system resources. It writes only into an isolated temporary build
folder; temporary files are removed after the result is loaded or the build ends.
Place project dependencies beneath the main file's folder. References to other
personal folders are blocked. Do not use a broad folder as a LaTeX project root
when the document should not read neighboring files.

The app rejects main sources over 16 MiB and PDFs over 64 MiB. It polls the
compiler approximately every 50 ms and stops builds after two minutes, a
1 MiB compiler log or 128 MiB of temporary files; growth between checks can
exceed those thresholds. Displayed diagnostics are truncated to 64 KiB. These
checks are not a hard disk or process-memory quota. **Cancel**, completion and
normal app shutdown stop/reap the worker and release temporary files. Runtime
checks verify the covered workflows, not a comprehensive security clearance.
The Android APK and Windows build do not include this macOS compiler runtime;
they can still show LaTeX source and already compiled PDFs.

## Agent commands and validation

The authenticated, opt-in bridge exposes:

| Method | Parameters | Effect |
| --- | --- | --- |
| `app.latex.compile` | `{path?: "/absolute/main.tex"}` | Open and compile the saved source; omitted path uses the active source |
| `app.latex.inspect` | `{}` | Compiler availability/state, diagnostics, deferred result and preview tab IDs |
| `app.latex.cancel` | `{}` | Request cancellation of the active build |
| `app.latex.preview` | `{path?: "/absolute/main.tex"}` | Show the latest result for that source |
| `app.latex.save` | `{path?: "/absolute/main.tex"}` | Open the native Save PDF dialog for the latest result |

The current upstream `ui.pick {save: ...}` automation reply is incompatible
with Reader’s save flow; it does not validate a saved PDF. Use the native Save
dialog. The focused smoke check below answers that dialog through macOS
Accessibility, targeting only its own test process and synthetic output folder.
It requires Accessibility access for the terminal/test runner.

Development runtime inputs and provisioning are described in
[LaTeX runtime packaging](LATEX_RUNTIME.md).
A focused check is available as:

```sh
POLYMATH_QA_BINARY="$PWD/dist/Polymath-verify.app/Contents/MacOS/Polymath" \
  python3 tests/latex_smoke.py
```

The script creates synthetic LaTeX, relative includes and an image; exercises
compilation, PDF saving/content, recompile, diagnostics, cancellation and deferred
preview; and captures light/dark UI. Results are written to `artifacts/latex/`.
The 0.9.0/build 68 Mac candidate passed five focused host/runtime regressions
and the six native workflow checks on 4 December 2026. See the
[LaTeX receipt](validation/latex-0.9.0.json) for the tested executable hash,
screenshots, native-save evidence and automation limitations, and the
[validation record](VALIDATION.md) for package delivery status.
