# Mac Utilities delivery evidence

Final Mac delivery: **0.9.6/build 74, 14 December 2026**. See [the receipt](../macos-0.9.6.json) for exact package hashes, source overlay and limits.

The final signed, stripped executable passes 273 cases across 67 Utilities, 440 manually rejected routes, 8 consolidated duplicate routes and 29 Image/Media rejections. Nine focused Rust regressions and nine Python harness tests pass.

Native captures cover three Mac window sizes in both themes, the bounded Workspaces menu and Escape, category/search/open/Run/return, draft output preservation and visible invalid-input errors. The Mac minimum width is 980 points. Headless sidebar tests additionally assert bounded popup rows, fixed module navigation and draft preservation. This is not every-form or physical-phone acceptance.

Five representative owned-window screenshots are retained here. The 18 original captures remain locally under the native run recorded in final-visual-review.json. The catalogue and native reports identify their actual tested executable hash.

Build and bundle receipts use the shared offline Cargo cache with one worker. strip-menu.json records symbol removal and the final re-signed executable. mounted.json compares every mounted installer payload file to the installed app. installed.json records normal launch without an owned TCP listener. Temporary executables and superseded bundles/installers were retired.

The whole-workspace formatting limitation, missing upstream license text and incomplete full security audit remain open as described in the delivery receipt.

Compiler logs here have trailing whitespace normalized; raw originals remain in the local artifact folder.
