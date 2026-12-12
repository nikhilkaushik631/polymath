//! Icon catalogue metadata. Native decoding and export use the isolated desktop host.
use crate::{Output, Parameters, Tool};

pub const ISOLATED_DESKTOP_REQUIRED: &str =
    "isolated-desktop-required: Icon generation requires the isolated Polymath desktop worker.";

pub static TOOLS: &[Tool] = &[
    Tool {
        id: "favicon-generator",
        name: "Favicon Generator",
        category: "Images",
        description: "Create a website icon package with PNGs, a multi-size ICO, web manifest and installation HTML.",
        input_label: "Icon request (JSON)",
        input_hint: r##"{"source":{"kind":"text","text":"P","weight":800,"color":"#111111"},"export":true}"##,
        fields: &[],
    },
    Tool {
        id: "image-to-ico",
        name: "Image to ICO",
        category: "Images",
        description: "Create an ICO from an image, letters or emoji, choosing frames from 16 to 256 pixels.",
        input_label: "Icon request (JSON)",
        input_hint: r##"{"source":{"kind":"text","text":"P","weight":800,"color":"#111111"},"export":true}"##,
        fields: &[],
    },
    Tool {
        id: "text-favicon",
        name: "Letter or Emoji Favicon",
        category: "Images",
        description: "Turn letters or emoji into website icons with adjustable weight, color, shape and padding.",
        input_label: "Icon request (JSON)",
        input_hint: r##"{"source":{"kind":"text","text":"P","weight":800,"color":"#111111"},"export":true}"##,
        fields: &[],
    },
    Tool {
        id: "app-icon-generator",
        name: "App Icon Generator",
        category: "Images",
        description: "Generate 19 PNG sizes for iOS and Android from an image, letters or emoji, packaged in one ZIP.",
        input_label: "Icon request (JSON)",
        input_hint: r##"{"source":{"kind":"text","text":"P","weight":800,"color":"#111111"},"export":true}"##,
        fields: &[],
    },
];

pub fn is_tool(id: &str) -> bool {
    TOOLS.iter().any(|tool| tool.id == id)
}

pub fn run(id: &str, _input: &str, _params: &Parameters) -> Result<Output, String> {
    if !is_tool(id) {
        return Err("Unknown icon tool.".into());
    }
    Err(ISOLATED_DESKTOP_REQUIRED.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn icon_descriptors_have_no_path_fields_or_in_process_rendering() {
        for tool in TOOLS {
            assert_eq!(tool.category, "Images");
            assert!(tool.fields.is_empty());
            assert_eq!(
                run(tool.id, tool.input_hint, &Parameters::new()).unwrap_err(),
                ISOLATED_DESKTOP_REQUIRED
            );
        }
        assert!(!is_tool("icon-unknown"));
    }
}
