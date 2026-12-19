#!/usr/bin/env python3
"""Small, explicit-serial Android emulator evidence helper; never starts an emulator.

Examples (from the repository root):
  python3 tests/android_portrait_smoke.py --serial emulator-5554 prepare --apk dist/android/Polymath-arm64-debug.apk
  python3 tests/android_portrait_smoke.py --serial emulator-5554 view --width 360 --theme light
  python3 tests/android_portrait_smoke.py --serial emulator-5554 capture --label reader-360-light
  python3 tests/android_portrait_smoke.py --serial emulator-5554 voice-watch --seconds 20
  python3 tests/android_portrait_smoke.py --serial emulator-5554 cancel-voice

Operate the actual app with adb taps/swipes between captures. Files are synthetic,
installed through run-as into Files > PolymathQA. Optional --ocr-helper reuses an
already compiled native_ui_helper binary; this script never compiles Swift.
Screenshots/logs are observations, not a claim that features passed. Voice watch
must be started while narration is active. Backend cancellation is distinct from
checking the visible Stop button. No model downloads or private voice extraction.
"""
from pathlib import Path
import argparse
import hashlib
import json
import re
import shlex
import shutil
import struct
import subprocess
import time
import zipfile
import zlib

from mobile_shell_native import fixture_pdf, fixture_png

ROOT = Path(__file__).resolve().parents[1]
PACKAGE = "app.polymath"


def expected_version(manifest):
    gradle = manifest.read_text()
    code = re.search(r"^\s*versionCode\s+(\d+)\s*$", gradle, re.MULTILINE)
    name = re.search(r"""^\s*versionName\s+['"]([^'"]+)['"]\s*$""", gradle, re.MULTILINE)
    if not code or not name:
        raise RuntimeError(f"Cannot identify the expected version in {manifest}")
    return code[1], name[1]


def command(args, *, timeout=30, data=None, check=True):
    result = subprocess.run([str(arg) for arg in args], input=data, capture_output=True, timeout=timeout)
    if check and result.returncode:
        raise RuntimeError(f"Command failed ({result.returncode}): {args[0]}: "
                           + result.stderr.decode(errors="replace")[-2000:])
    return result


def fixtures(directory, ffmpeg=None):
    """Generate only original QA content; no user documents or online assets."""
    directory.mkdir(parents=True, exist_ok=False)
    fixture_pdf(directory / "Reading.pdf")
    from reportlab.pdfgen import canvas
    pdf = canvas.Canvas(str(directory / "Scrolling.pdf"), pagesize=(300, 400))
    for page in range(1, 4):
        pdf.setFont("Helvetica", 20)
        pdf.drawString(24, 350, f"Reading page {page}")
        pdf.setFont("Helvetica", 12)
        pdf.drawString(24, 320, "Select these words and read them aloud.")
        pdf.drawString(24, 290, "Swipe to reach the next numbered page.")
        pdf.showPage()
    pdf.save()
    fullscreen = canvas.Canvas(str(directory / "Fullscreen.pdf"), pagesize=(300, 400))
    fullscreen.showFullScreen0()
    fullscreen.drawString(24, 320, "Open directly on the reading page.")
    fullscreen.showPage()
    fullscreen.save()
    blank = canvas.Canvas(str(directory / "Blank.pdf"), pagesize=(300, 400))
    blank.showPage()
    blank.save()
    with zipfile.ZipFile(directory / "Reading archive.zip", "w", zipfile.ZIP_DEFLATED) as archive:
        archive.writestr("notes/first.txt", b"First archive item.\n")
        archive.writestr("notes/second.txt", b"Second archive item.\n")
    fixture_png(directory / "Image.png")
    scanned = canvas.Canvas(str(directory / "Scanned.pdf"), pagesize=(300, 400))
    scanned.drawImage(str(directory / "Image.png"), 24, 100, width=240, height=160)
    scanned.showPage()
    scanned.save()
    # Four distinct corners make incorrect cropping/default fit visible.
    def png_chunk(kind, data):
        return (struct.pack(">I", len(data)) + kind + data
                + struct.pack(">I", zlib.crc32(kind + data) & 0xffffffff))
    width, height = 900, 1200
    top = b"\0" + bytes((43, 108, 139)) * (width // 2) + bytes((210, 159, 77)) * (width // 2)
    bottom = b"\0" + bytes((106, 136, 108)) * (width // 2) + bytes((147, 102, 122)) * (width // 2)
    (directory / "Portrait.png").write_bytes(
        b"\x89PNG\r\n\x1a\n"
        + png_chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0))
        + png_chunk(b"IDAT", zlib.compress(top * (height // 2) + bottom * (height // 2)))
        + png_chunk(b"IEND", b""))
    (directory / "Reading.txt").write_text("Polymath voice and scrolling test.\n" +
        "Morning light falls across a quiet garden. This is synthetic test text.\n" * 80)
    (directory / "A very long reference document name for portrait file actions and export.txt").write_text(
        "The file name should truncate while Open, Export, and File actions stay reachable.\n")
    entries = {
        "mimetype": "application/epub+zip",
        "META-INF/container.xml": '<container xmlns="urn:oasis:names:tc:opendocument:xmlns:container" version="1.0"><rootfiles><rootfile full-path="OPS/book.opf" media-type="application/oebps-package+xml"/></rootfiles></container>',
        "OPS/book.opf": '<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">polymath-qa</dc:identifier><dc:title>Portrait reading</dc:title><dc:language>en</dc:language></metadata><manifest><item id="one" href="one.xhtml" media-type="application/xhtml+xml"/><item id="nav" href="nav.xhtml" properties="nav" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="one"/></spine></package>',
        "OPS/nav.xhtml": '<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><head><title>Contents</title></head><body><nav epub:type="toc"><ol><li><a href="one.xhtml">Opening chapter</a></li></ol></nav></body></html>',
        "OPS/one.xhtml": '<html xmlns="http://www.w3.org/1999/xhtml"><head><title>Opening chapter</title></head><body><h1>Opening chapter</h1>' + '<p>Morning light falls across a quiet garden. Reading should remain comfortable while scrolling.</p>' * 80 + '</body></html>',
    }
    entries["OPS/book.opf"] = entries["OPS/book.opf"].replace(
        '</manifest>', '<item id="two" href="two.xhtml" media-type="application/xhtml+xml"/></manifest>'
    ).replace('</spine>', '<itemref idref="two"/></spine>')
    entries["OPS/nav.xhtml"] = entries["OPS/nav.xhtml"].replace(
        '</ol>', '<li><a href="two.xhtml">Afternoon chapter</a></li></ol>')
    entries["OPS/two.xhtml"] = '<html xmlns="http://www.w3.org/1999/xhtml"><head><title>Afternoon chapter</title></head><body><h1>Afternoon chapter</h1><p>The second chapter verifies contents navigation and clearing an earlier text selection.</p></body></html>'
    with zipfile.ZipFile(directory / "Reading.epub", "w") as archive:
        for name, text in entries.items():
            archive.writestr(name, text, compress_type=zipfile.ZIP_STORED if name == "mimetype" else zipfile.ZIP_DEFLATED)
    # Reuse the installed fixture libraries from native_smoke.py. These small,
    # original documents exercise Reader → Edit and slideshow → Back on Android.
    from docx import Document
    from openpyxl import Workbook
    from pptx import Presentation
    document = Document()
    document.add_heading("Portrait editing", 1)
    document.add_paragraph("Select these words, then read them aloud.")
    document.save(directory / "Writing.docx")
    workbook = Workbook()
    workbook.active.append(["Item", "Value"])
    workbook.active.append(["Morning", 42])
    workbook.save(directory / "Table.xlsx")
    presentation = Presentation()
    for title in ("First slide", "Second slide"):
        slide = presentation.slides.add_slide(presentation.slide_layouts[0])
        slide.shapes.title.text = title
        slide.placeholders[1].text = "Portrait slideshow and return-to-editor check"
    presentation.save(directory / "Slides.pptx")
    presentation.slide_width, presentation.slide_height = 12192000, 6858000
    presentation.save(directory / "WideSlides.pptx")
    if ffmpeg:
        for name, color, tone in [("Clip-red.mp4", "red", "440"), ("Clip-blue.mp4", "blue", "660")]:
            command([ffmpeg, "-nostdin", "-v", "error", "-f", "lavfi", "-i", f"color=c={color}:s=360x640:r=24",
                     "-f", "lavfi", "-i", f"sine=frequency={tone}:sample_rate=48000", "-t", "3",
                     "-c:v", "libx264", "-threads", "1", "-preset", "veryfast", "-crf", "30",
                     "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "64k", "-movflags", "+faststart", directory / name], timeout=45)
    return [{"name": p.name, "bytes": p.stat().st_size, "sha256": hashlib.sha256(p.read_bytes()).hexdigest()}
            for p in sorted(directory.iterdir())]


class Emulator:
    def __init__(self, adb, serial, *, version_code, version_name):
        self.version_code, self.version_name = version_code, version_name
        if not re.fullmatch(r"emulator-\d+", serial):
            raise ValueError("Use an explicit emulator-NNNN serial; physical devices are refused")
        self.adb, self.serial = adb, serial
        if self.shell("getprop", "ro.kernel.qemu").strip() != b"1":
            raise RuntimeError("Target does not identify as an emulator")
        if "arm64-v8a" not in self.shell("getprop", "ro.product.cpu.abilist").decode():
            raise RuntimeError("The supplied APK needs an ARM64 emulator")
        if self.shell("getprop", "ro.build.version.sdk").strip() != b"35":
            raise RuntimeError("This acceptance run requires the planned API 35 emulator")

    def call(self, *args, **options):
        return command([self.adb, "-s", self.serial, *args], **options)

    def shell(self, *args, **options):
        return self.call("shell", " ".join(shlex.quote(str(x)) for x in args), **options).stdout

    def private(self, *args, **options):
        return self.shell("run-as", PACKAGE, *args, **options)

    def version(self):
        text = self.shell("dumpsys", "package", PACKAGE).decode(errors="replace")
        code = re.search(r"\bversionCode=(\d+)", text)
        name = re.search(r"\bversionName=([^\s]+)", text)
        if not code or not name or code[1] != self.version_code or name[1] != self.version_name:
            raise RuntimeError(f"Expected {PACKAGE} {self.version_name}/code {self.version_code}; found "
                               + (f"{name[1]}/{code[1]}" if code and name else "no installed package"))
        return {"versionCode": code[1], "versionName": name[1]}

    def speech(self):
        names = self.private("ls", "files/speech-audio", check=False).decode().splitlines()
        sessions = {}
        for name in names[:32]:
            if not re.fullmatch(r"\d+-\d+", name):
                continue
            data = self.private("head", "-c", "4097", f"files/speech-audio/{name}/status.json", check=False)
            try:
                if len(data) <= 4096:
                    sessions[name] = json.loads(data)
            except (ValueError, UnicodeDecodeError):
                sessions[name] = {"state": "not_observed"}
        return sessions

    def cancel_voice(self):
        active = [name for name, state in self.speech().items() if state.get("state") == "ready"]
        if not active:
            raise RuntimeError("No active speech session observed; cancellation has not been tested")
        for name in active:
            self.private("touch", f"files/speech-audio/{name}/cancel")
        deadline = time.monotonic() + 10
        while time.monotonic() < deadline:
            current = self.speech()
            if all(name not in current or current[name].get("state") == "error" for name in active):
                return {"backendCancellationObserved": True, "sessions": active, "after": current,
                        "limitation": "This does not validate the visible Stop button or voice quality"}
            time.sleep(0.2)
        raise RuntimeError("Speech backend did not acknowledge cancellation within 10 seconds")

    def evidence(self, directory, label, ocr=None):
        shot = directory / f"{label}.png"
        data = self.call("exec-out", "screencap", "-p").stdout
        if not data.startswith(b"\x89PNG") or len(data) > 16 * 1024 * 1024:
            raise RuntimeError("Invalid or oversized emulator screenshot")
        shot.write_bytes(data)
        pid = self.shell("pidof", PACKAGE, check=False).decode().strip()
        logs = self.call("logcat", "-d", "-t", "300", "-v", "threadtime", *(["--pid=" + pid] if re.fullmatch(r"\d+", pid) else []), timeout=15).stdout
        (directory / f"{label}.log").write_bytes(logs[-256 * 1024:])
        # Audio diagnostics contain state only; never copy voice files or PCM.
        audio = self.shell("dumpsys", "audio")
        (directory / f"{label}-audio.txt").write_bytes(audio[:128 * 1024])
        flinger = self.shell("dumpsys", "media.audio_flinger")
        (directory / f"{label}-audio-flinger.txt").write_bytes(flinger[:256 * 1024])
        result = {"status": "observations_only", "screenshot": str(shot), "pid": pid or None,
                  "speech": self.speech(), "audioDiagnostics": f"{label}-audio.txt",
                  "audioFlingerDiagnostics": f"{label}-audio-flinger.txt"}
        if ocr:
            result["ocr"] = json.loads(command([ocr, "ocr-rects", shot], timeout=30).stdout)
        return result


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--serial", required=True)
    parser.add_argument("--version-manifest", type=Path, default=ROOT / "android/app/build.gradle",
                        help="build.gradle of the exact Android source checkout used for this candidate")
    parser.add_argument("--adb", type=Path, default=ROOT / ".toolchains/android-sdk/platform-tools/adb")
    parser.add_argument("--output", type=Path, default=ROOT / "artifacts/android-emulator")
    parser.add_argument("--ocr-helper", type=Path, help="Existing native_ui_helper executable; never built automatically")
    commands = parser.add_subparsers(dest="action", required=True)
    prepare = commands.add_parser("prepare", help="Install exact APK and seed synthetic documents")
    prepare.add_argument("--apk", required=True, type=Path)
    prepare.add_argument("--aapt", type=Path, default=ROOT / ".toolchains/android-sdk/build-tools/35.0.0/aapt")
    prepare.add_argument("--ffmpeg", default=shutil.which("ffmpeg"))
    view = commands.add_parser("view", help="Set portrait viewport/system theme, then launch Polymath")
    view.add_argument("--width", type=int, choices=(320, 360, 390, 412), required=True)
    view.add_argument("--theme", choices=("light", "dark"), required=True)
    capture = commands.add_parser("capture")
    capture.add_argument("--label", required=True)
    watch = commands.add_parser("voice-watch")
    watch.add_argument("--seconds", type=int, choices=range(1, 61), default=20)
    commands.add_parser("cancel-voice", help="Cancel a currently observed backend session without killing the app")
    args = parser.parse_args()
    if args.action == "capture" and not re.fullmatch(r"[a-zA-Z0-9_-]{1,80}", args.label):
        parser.error("Use a short alphanumeric capture label")
    version_code, version_name = expected_version(args.version_manifest)
    emulator = Emulator(args.adb.resolve(strict=True), args.serial, version_code=version_code, version_name=version_name)
    stamp = time.strftime("%Y%m%dT%H%M%S") + f"-{time.time_ns() % 1000000:06d}"
    directory = args.output.resolve() / (args.action + "-" + stamp)
    directory.mkdir(parents=True, exist_ok=False)
    result = {"serial": args.serial, "action": args.action, "status": "incomplete"}
    try:
        if args.action == "prepare":
            apk = args.apk.resolve(strict=True)
            badging = command([args.aapt, "dump", "badging", apk]).stdout.decode()
            package = re.search(r"^package: name='([^']+)' versionCode='([^']+)' versionName='([^']+)'", badging)
            if not package or package[1] != PACKAGE or package[2] != version_code or package[3] != version_name:
                raise RuntimeError(f"Supplied APK is not the expected {version_name}/code{version_code} candidate")
            if not args.ffmpeg:
                raise RuntimeError("Existing ffmpeg is required for the small synthetic video fixture")
            with apk.open("rb") as stream:
                result["apkSha256"] = hashlib.file_digest(stream, "sha256").hexdigest()
            emulator.call("install", "-r", apk, timeout=180)
            result["version"] = emulator.version()
            result["fixtures"] = fixtures(directory / "fixtures", args.ffmpeg)
            emulator.private("mkdir", "-p", "files/Documents/PolymathQA")
            for item in result["fixtures"]:
                source = directory / "fixtures" / item["name"]
                if item["bytes"] > 2 * 1024 * 1024:
                    raise RuntimeError("Synthetic fixture unexpectedly exceeds 2 MB")
                target = "files/Documents/PolymathQA/" + item["name"]
                emulator.private("sh", "-c", "cat > " + shlex.quote(target), data=source.read_bytes())
                actual = emulator.private("sha256sum", target).decode().split()[0]
                if actual != item["sha256"]:
                    raise RuntimeError("Device fixture checksum mismatch")
            result["status"] = "installed_and_seeded_not_feature_validated"
        else:
            result["version"] = emulator.version()
            if args.action == "view":
                width = args.width * 2
                height = {320: 1280, 360: 1280, 390: 1688, 412: 1700}[args.width]
                emulator.shell("wm", "size", f"{width}x{height}")
                emulator.shell("wm", "density", "320")
                emulator.shell("settings", "put", "system", "accelerometer_rotation", "0")
                emulator.shell("settings", "put", "system", "user_rotation", "0")
                emulator.shell("cmd", "uimode", "night", "yes" if args.theme == "dark" else "no")
                emulator.shell("am", "start", "-n", PACKAGE + "/.PolymathActivity")
                result.update(status="configured_not_visual_validated", widthDp=args.width,
                              systemTheme=args.theme,
                              appTheme="Select Light/Dark in Polymath Settings and verify visually")
            elif args.action == "capture":
                result.update(emulator.evidence(directory, args.label, args.ocr_helper))
            elif args.action == "voice-watch":
                observations = []
                for _ in range(args.seconds * 2):
                    observations.append({"at": time.time(), "sessions": emulator.speech()})
                    time.sleep(0.5)
                result.update(status="observations_only", observations=observations,
                              activeSessionObserved=any(v.get("state") == "ready" for o in observations for v in o["sessions"].values()))
                result.update(emulator.evidence(directory, "voice", args.ocr_helper))
            else:
                result.update(emulator.cancel_voice(), status="backend_cancellation_observed")
    except Exception as error:
        result.update(status="failed", error=str(error))
        raise
    finally:
        (directory / "result.json").write_text(json.dumps(result, indent=2) + "\n")
        print(directory / "result.json")


if __name__ == "__main__":
    main()
