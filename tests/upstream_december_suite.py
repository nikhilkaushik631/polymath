#!/usr/bin/env python3
"""Run the first December backport regressions serially, offline, in the shared cache."""
import json
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "artifacts" / "upstream-december-tests"
CASES = [
    ("writer-delete-all-comments", "writer/crates/engine", ["--lib", "delete_all_"]),
    ("writer-delete-comments-selection", "writer/crates/engine", ["--lib", "bulk_comment_deletion_preserves_selection_identity_and_redo"]),
    ("writer-delete-comments-cycles", "writer/crates/engine", ["--lib", "delete_resolved_rejects_invalid_ids_and_handles_parent_cycles"]),
    ("writer-delete-comments-menu", "writer/crates/ui-egui", ["--lib", "review_delete_menu_removes_resolved_or_all_comments_and_undoes"]),
    ("reader-delete-confirmation", "reader/crates/ui-egui", ["--test", "it", "pages_delete_ask"]),
    ("reader-delete-confirmation-identity", "reader/crates/ui-egui", ["--test", "it", "page_delete_ask"]),
    ("reader-delete-confirmation-theme", "reader/crates/ui-egui", ["--test", "it", "page_delete_confirmation_theme_capture"]),
    ("writer-depth-bound", "writer/crates/engine", ["--lib", "native_json_nesting_stays_bounded"]),
    ("writer-deep-reopen", "writer/crates/engine", ["--lib", "deep_tables_opened_from_a_word_file_reopen_from_a_json_save"]),
    ("writer-date-period", "writer/crates/engine", ["--lib", "word_date_picture_accepts_short_day_period_tokens_without_changing_literals"]),
    ("reader-thumbnails", "reader/crates/ui-egui", ["--lib", "organize_thumbnails_change_revision_on_rotation_and_document_switch"]),
    ("reader-close-dialogs", "reader/crates/ui-egui", ["--test", "it", "control::closing_dialogs_dismisses_shortcuts_and_preserves_the_document"]),
    ("sheets-spill-list", "sheets/crates/engine", ["--lib", "spill_validation_lists_update_and_survive_xlsx_reopen"]),
    ("sheets-validation-dialog", "sheets/crates/ui-egui", ["--lib", "data_validation_reopens_a_spill_source_with_its_formula_marker"]),
    ("sheets-page-orientation", "sheets/crates/ui-egui", ["--test", "it", "page_setup_orientation::"]),
    ("sheets-page-margins", "sheets/crates/ui-egui", ["--test", "it", "page_setup_margins::"]),
    ("sheets-header-paste", "sheets/crates/ui-egui", ["--test", "it", "header_menus_paste_values_across_the_selected_row_or_column"]),
    ("slides-group-drag", "slides/crates/engine", ["--lib", "shift_before_pointer_down_moves_both_selected_pictures"]),
    ("slides-shift-click", "slides/crates/engine", ["--lib", "shift_click_deselects_on_release_and_cancel_keeps_the_selection"]),
    ("slides-find-paint", "slides/crates/ui-egui", ["--lib", "canvas::find::tests::"]),
    ("slides-find-invalidation", "slides/crates/ui-egui", ["--lib", "find_highlight_rejects_stale_queries_documents_and_edits"]),
    ("slides-transition-cut", "slides/crates/ui-egui", ["--lib", "a_click_during_a_transition_only_finishes_it"]),
    ("slides-transition-entrance", "slides/crates/ui-egui", ["--lib", "cutting_a_transition_starts_the_deferred_entrance_and_media_clock"]),
    ("images-toast-layer", "lightcraft/crates/ui-egui", ["--lib", "a_toast_is_drawn_below_an_open_dialog_and_above_its_backdrop"]),
    ("audio-metadata-continuity", "framework/craft-libs/crates/audio", ["--features", "aac-decode,aac-encode", "--lib", "nora_pce_"]),
    ("audio-unsupported-frame", "framework/craft-libs/crates/audio", ["--features", "aac-decode,aac-encode", "--lib", "parsed_config_rejects_960_sample_frames_before_decoding"]),
    ("pdf-stream-clipping", "framework/craft-libs/crates/pdf", ["--features", "raster", "--lib", "interpretation::"]),
    ("writer-paste-event", "writer/crates/ui-egui", ["--lib", "paste_event"]),
    ("canvas-paste-owner", "framework/craft-libs/crates/ui-canvas", ["--test", "it", "a_paste_events_text_"]),
    ("shortcut-f6-capture", "framework/craft-libs/crates/ui-contract", ["--test", "it", "a_focused_recorder_records_f6_instead_of_moving_panes"]),
]


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    selected = set(sys.argv[1:])
    unknown = selected - {case[0] for case in CASES}
    if unknown:
        raise SystemExit(f"Unknown cases: {sorted(unknown)}")
    results = []
    for name, crate, args in CASES:
        if selected and name not in selected:
            continue
        if shutil.disk_usage(ROOT).free < 8 * 1024**3:
            raise SystemExit("Less than 8 GiB free; stop before another build.")
        command = [sys.executable, "packaging/test-upstream-crate.py", "../" + crate, "--", *args]
        start = time.monotonic()
        log = OUT / (name + ".log")
        print(f"Running {name}", flush=True)
        with log.open("w") as stream:
            result = subprocess.run(command, cwd=ROOT, stdout=stream, stderr=subprocess.STDOUT)
        output = log.read_text()
        summaries = re.findall(r"test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored", output)
        passed = sum(int(item[1]) for item in summaries)
        ok = result.returncode == 0 and passed > 0 and all(item[0] == "ok" for item in summaries)
        record = dict(case=name, status="passed" if ok else "failed", passed=passed,
                      exit_code=result.returncode, seconds=round(time.monotonic() - start, 2),
                      command=command[1:], log=str(log.relative_to(ROOT)))
        (OUT / (name + ".json")).write_text(json.dumps(record, indent=2) + "\n")
        results.append(record)
        (OUT / "latest-run.json").write_text(json.dumps(results, indent=2) + "\n")
        print(f"{name}: {record['status']} ({passed} tests)", flush=True)
        if not ok:
            print("\n".join(output.splitlines()[-35:]), flush=True)
            return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
