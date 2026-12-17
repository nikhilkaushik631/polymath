#!/usr/bin/env python3
"""Run existing host regressions against one already-built full-target test binary.

Build once with `cargo test --offline --lib --no-run` in the candidate host.
Pass the emitted test executable; this runner never invokes another build.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import time

CASES = [
    "media_view::local_media_file_tests::paused_video_seek_and_stop_decode_without_starting_playback",
    "media_view::local_media_file_tests::pending_video_frame_has_a_deadline_and_completion_stops_polling",
    "media_view::local_media_file_tests::rotated_video_texture_fits_portrait_and_maps_source_corners_without_copying_pixels",
    "office_preview::tests::presentation_preview_rejects_oversized_files_and_directories_before_reading",
    "whiteboard::tests::boards_and_names_survive_reopening_the_local_file",
    "whiteboard::tests::tagged_geometry_round_trips_saved_bytes_and_legacy_decimal_numbers",
    "whiteboard::tests::invalid_saved_geometry_and_versions_preserve_file_and_open_draft",
    "tests::reader_first_open_keeps_switchable_and_closable_file_tabs",
    "tests::explicit_pdf_edit_keeps_edit_tools_after_async_open",
    "tests::reader_pending_open_finishes_after_switching_workspace",
    "tests::reader_selects_remaining_preview_after_confirmed_pdf_close",
    "tests::slides_presenter_uses_current_distinct_native_display_count",
    "tests::slideshow_ends_when_native_fullscreen_exits_but_waits_for_entry",
    "tests::presentation_fullscreen_fits_one_slide_and_restores_reader_view",
    "tests::workspace_switches_preserve_three_documents_and_undo",
    "tests::native_close_is_guarded_when_menu_bar_is_unavailable",
    "tests::presenter_viewport_close_does_not_close_the_application",
    "tests::reader_shortcut_uses_saved_key_and_releases_previous_key",
    "tests::all_editor_fonts_survive_repeated_real_ui_passes",
    "tests::settings_gear_collects_app_preferences",
    "tests::toolbar_mic_appears_only_in_text_editing_workspaces",
    "media_view::local_media_file_tests::pausing_an_explicit_audio_open_cancels_pending_playback_after_probe",
    "media_view::local_media_file_tests::explicit_video_open_autoplays_but_preview_and_cancelled_open_stay_silent",
    "media_view::local_media_file_tests::desktop_media_controls_fit_short_and_narrow_windows_and_restore_muted_volume",
    "media_view::local_media_file_tests::opaque_video_upload_preserves_pixel_bytes_and_rejects_invalid_frames",
    "media_view::local_media_file_tests::local_sparse_wav_over_512_mib_opens_file_backed_without_autoplay",
    "tests::shared_file_panel_fallback_stays_visible_across_workspaces",
    "tests::shared_file_panel_replace_confirmation_keeps_its_save_ticket",
    "automation::routing_tests::expired_editor_reply_cancels_a_queued_mutation_before_later_dispatch",
    "automation::routing_tests::expired_editor_reply_preserves_started_work_and_reports_uncertainty",
    "automation::routing_tests::completed_editor_reply_wins_over_elapsed_timeout",
    "automation::routing_tests::expired_images_reply_withdraws_only_unclaimed_requests",
]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--case", action="append", choices=CASES)
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    names = args.case or CASES
    # Debug framework layouts need the same 16 MiB test stack as Images upstream.
    # This affects test children only, never the installed application.
    env = os.environ.copy()
    env.setdefault("RUST_MIN_STACK", "16777216")
    listing = subprocess.run([str(binary), "--list"], check=True, capture_output=True,
                             text=True, timeout=30).stdout
    available = {line.removesuffix(": test") for line in listing.splitlines() if line.endswith(": test")}
    missing = set(names) - available
    if missing:
        raise SystemExit(f"Test binary is missing selected regressions: {sorted(missing)}")
    root = Path(__file__).resolve().parents[1]
    out = root / "artifacts/upstream-host-tests"
    out.mkdir(parents=True, exist_ok=True)
    with binary.open("rb") as stream:
        binary_hash = hashlib.file_digest(stream, "sha256").hexdigest()
    receipt = {"binary_sha256": binary_hash, "status": "running", "cases": [],
               "rust_min_stack": env["RUST_MIN_STACK"],
               "limits": ["Rust regressions; not physical input, audible listening or native-window acceptance."]}
    for name in names:
        start = time.monotonic()
        log = out / (name.replace("::", "-") + ".log")
        command = [str(binary), name, "--exact", "--test-threads=1", "--nocapture"]
        try:
            with log.open("w") as stream:
                result = subprocess.run(command, cwd=root, stdout=stream,
                                        stderr=subprocess.STDOUT, timeout=180, env=env)
            output = log.read_text()
            ok = result.returncode == 0 and bool(re.search(r"test result: ok\. 1 passed; 0 failed", output))
            code = result.returncode
        except subprocess.TimeoutExpired:
            ok, code = False, "timeout"
        receipt["cases"].append({"test": name, "status": "passed" if ok else "failed",
                                 "exit_code": code, "seconds": round(time.monotonic() - start, 2),
                                 "log": str(log.relative_to(root))})
        receipt["status"] = "running" if ok else "failed"
        (out / "results.json").write_text(json.dumps(receipt, indent=2) + "\n")
        print(f"{name}: {'passed' if ok else 'failed'}", flush=True)
        if not ok:
            print("\n".join(log.read_text().splitlines()[-35:]))
            return 1
    receipt["status"] = "passed"
    (out / "results.json").write_text(json.dumps(receipt, indent=2) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
