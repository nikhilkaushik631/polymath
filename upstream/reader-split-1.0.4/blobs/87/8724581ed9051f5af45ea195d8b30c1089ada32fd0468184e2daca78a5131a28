//! An activated delivery checkout is a source selector, never the app to compile.
use std::{env, path::PathBuf, process};

fn main() {
    // Watch the existing directory so creating the selector invalidates Cargo
    // without a missing-file dependency rebuilding every inactive checkout.
    println!("cargo:rerun-if-changed=upstream");
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap_or_default());
    if root.join("upstream/active.json").symlink_metadata().is_ok() {
        println!(
            "cargo:error=This checkout selects an accepted source snapshot. Run ./packaging/verify.sh quick (or release) to verify and build that workspace; direct Cargo here would compile the older sibling sources."
        );
        process::exit(1);
    }
}
