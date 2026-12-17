#!/usr/bin/env python3
"""Run full-target integration regressions using the staged host's shared cache.

This extends the December baseline suite without claiming that pending tests pass.
Run from the reconstructed/staged host; never from the older live engine layout.
"""
import upstream_december_suite as suite

suite.CASES += [
    ("writer-accessibility-mixed-direction", "writer/crates/ui-egui", ["--lib", "mixed_direction_access_runs_preserve_logical_text_and_character_geometry"]),
    ("writer-accessibility-rotation", "writer/crates/ui-egui", ["--lib", "rotated_access_runs_follow_the_cells_reading_direction"]),
    ("writer-embedded-updates", "writer/crates/ui-egui", ["--lib", "updates_ui::embedded_tests::host_file_tabs_never_start_standalone_updates"]),
    ("reader-caret-affinity", "reader/crates/ui-egui", ["--lib", "caret_affinity_keeps_soft_wrap_edges_distinct_from_newlines"]),
    ("reader-replacement-selection", "reader/crates/ui-egui", ["--lib", "replacement_reports_unicode_character_range_and_live_selection"]),
    ("sheets-validation-resources", "sheets/crates/engine", ["--lib", "resource_tests::"]),
    ("sheets-validation-large-source", "sheets/crates/engine", ["--lib", "validation_list_search_reads_a_huge_source_within_its_budget"]),
    ("sheets-chart-rotation", "sheets/crates/ui-egui", ["--lib", "rotated_paint_chunks_preserve_shared_sources_and_child_transforms"]),
    ("slides-embedded-host", "slides/crates/ui-egui", ["--lib", "app::embedded_host_tests::"]),
    ("slides-embedded-updates", "slides/crates/ui-egui", ["--lib", "dialogs::updates_ui::tests::embedded_window_refuses_standalone_update_commands_and_dialogs"]),
    ("slides-target-pptx", "slides/crates/pptx", ["--lib", "target_format_regressions"]),
    ("slides-media-display", "slides/crates/media", ["--lib", "display::tests::"]),
    ("slides-media-frame-feed", "slides/crates/media", ["--lib", "feed::tests::"]),
    ("slides-media-file-source", "slides/crates/media", ["--test", "it", "file_source::"]),
    ("images-embedded-commands", "lightcraft/crates/ui-egui", ["--no-default-features", "--lib", "menus::polymath_host_tests::"]),
    ("images-embedded-activation", "lightcraft/crates/ui-egui", ["--no-default-features", "--lib", "app::runtime_menu_tests::embedded_activation_during_pass_defers_shell_input_to_next_frame"]),
    ("images-raw-white-balance", "lightcraft/crates/raw", ["--lib", "already_balanced_camera_samples_keep_their_as_shot_multipliers"]),
]

if __name__ == "__main__":
    raise SystemExit(suite.main())
