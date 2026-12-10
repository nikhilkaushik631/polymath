//! Explicit same-tool result reuse capabilities; never execute tools while rendering.
use super::*;

/// Whether an output can be offered as this tool's next input with unchanged options.
/// The caller must also enforce `fits_input` and retain ordinary run validation.
/// This describes a representation, not a guarantee that every repeated operation
/// stays within numeric/date bounds. New tools default to no reuse.
pub(super) fn supports_reuse(tool: &Tool, parameters: &Parameters) -> bool {
    if tool.input_label.is_empty() {
        return false;
    }
    match tool.id {
        // These operations consume and produce plain text without a direction change.
        "lowercase"
        | "uppercase"
        | "title-case"
        | "sentence-case"
        | "camel-case"
        | "pascal-case"
        | "snake-case"
        | "kebab-case"
        | "constant-case"
        | "dot-case"
        | "path-case"
        | "slug-generator"
        | "case-converter"
        | "remove-duplicate-lines"
        | "remove-empty-lines"
        | "remove-extra-spaces"
        | "reverse-lines"
        | "sort-lines"
        | "trim-whitespace"
        | "line-numbers"
        | "smart-quotes"
        | "text-cleaner"
        | "find-replace"
        | "shuffle-lines"
        | "rot13"
        // Formatting preserves the source representation and declared options.
        | "json-formatter"
        | "json-minifier"
        | "json-sort-keys"
        | "xml-formatter"
        // Date shifting retains YYYY-MM-DD; ISO formatting accepts its own output.
        // Roman numerals accept both integer and canonical Roman representations.
        | "add-days"
        | "iso-8601-formatter"
        | "roman-numerals" => true,
        "semver-calculator" => matches!(
            core::parameter(parameters, "operation", "Bump patch"),
            "Bump major" | "Bump minor" | "Bump patch"
        ),
        // Unit-bearing values, reports, request code, decoder outputs and changed
        // bases/directions need an explicit follow-up that updates related options.
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tool(id: &str) -> &'static Tool {
        core::find(id).expect("registered fixture tool")
    }

    #[test]
    fn safe_text_and_formatting_outputs_reenter_the_same_contract() {
        for (id, input) in [
            ("uppercase", "Straße café"),
            ("remove-duplicate-lines", "alpha\nalpha\nbeta\n"),
            ("json-formatter", r#"{"b":2,"a":[1,true]}"#),
            ("json-minifier", r#"{ "a": [1, true] }"#),
            ("json-sort-keys", r#"{"z":0,"a":1}"#),
            ("xml-formatter", "<root><item>one</item></root>"),
        ] {
            let parameters = Parameters::new();
            assert!(supports_reuse(tool(id), &parameters), "{id}");
            let first = core::run(id, input, &parameters).expect("first run");
            let repeated =
                core::run(id, &first.text, &parameters).expect("same options accept output");
            assert_eq!(repeated, first, "{id}");
        }
        let parameters = Parameters::new();
        assert!(supports_reuse(tool("rot13"), &parameters));
        let first = core::run("rot13", "Hello, 世界!", &parameters).expect("encode");
        let second = core::run("rot13", &first.text, &parameters).expect("repeat");
        assert_eq!(second.text, "Hello, 世界!");
    }

    #[test]
    fn reviewed_date_and_roman_outputs_remain_valid_inputs() {
        let parameters = Parameters::from([("days".into(), "2".into())]);
        let before = parameters.clone();
        assert!(supports_reuse(tool("add-days"), &parameters));
        let first =
            core::run("add-days", "2024-02-28", &parameters).expect("shift across leap day");
        assert_eq!(first.text, "2024-03-01");
        assert_eq!(
            core::run("add-days", &first.text, &parameters)
                .expect("repeat shift")
                .text,
            "2024-03-03"
        );
        assert_eq!(parameters, before);

        let parameters = Parameters::new();
        assert!(supports_reuse(tool("iso-8601-formatter"), &parameters));
        let first =
            core::run("iso-8601-formatter", "2024-02-29", &parameters).expect("format date");
        assert_eq!(
            core::run("iso-8601-formatter", &first.text, &parameters)
                .expect("format own ISO output"),
            first
        );
        assert!(supports_reuse(tool("roman-numerals"), &parameters));
        let first = core::run("roman-numerals", "XIV", &parameters).expect("Roman to integer");
        assert_eq!(first.text, "14");
        assert_eq!(
            core::run("roman-numerals", &first.text, &parameters)
                .expect("integer to Roman")
                .text,
            "XIV"
        );
    }

    #[test]
    fn version_bumps_allow_reuse_but_comparison_does_not() {
        assert!(supports_reuse(
            tool("semver-calculator"),
            &Parameters::new()
        ));
        for operation in ["Bump major", "Bump minor", "Bump patch"] {
            let parameters = Parameters::from([("operation".into(), operation.into())]);
            assert!(supports_reuse(tool("semver-calculator"), &parameters));
            let first =
                core::run("semver-calculator", "1.2.3-beta+build", &parameters).expect("bump");
            assert!(core::run("semver-calculator", &first.text, &parameters).is_ok());
        }
        for operation in ["Compare precedence", "Unknown operation"] {
            let parameters = Parameters::from([
                ("operation".into(), operation.into()),
                ("other".into(), "2.0.0".into()),
            ]);
            let before = parameters.clone();
            assert!(!supports_reuse(tool("semver-calculator"), &parameters));
            assert_eq!(parameters, before);
        }
    }

    #[test]
    fn generated_reports_and_requests_are_not_reusable_inputs() {
        for (id, input, parameters) in [
            (
                "area-converter",
                "2",
                Parameters::from([
                    ("from".into(), "hectare".into()),
                    ("to".into(), "m²".into()),
                ]),
            ),
            ("aspect-ratio", "1920", Parameters::new()),
            ("average-calculator", "2, 4, 6", Parameters::new()),
            ("curl-generator", "https://example.test/", Parameters::new()),
            (
                "fetch-generator",
                "https://example.test/",
                Parameters::new(),
            ),
            (
                "axios-generator",
                "https://example.test/",
                Parameters::new(),
            ),
            (
                "httpie-generator",
                "https://example.test/",
                Parameters::new(),
            ),
        ] {
            let first = core::run(id, input, &parameters).expect("valid fixture");
            assert!(!supports_reuse(tool(id), &parameters), "{id}");
            assert!(
                core::run(id, &first.text, &parameters).is_err(),
                "{id}: generated representation is not valid source input"
            );
        }
    }

    #[test]
    fn units_dates_and_direction_changes_default_to_no_reuse() {
        for id in [
            "length-converter",
            "weight-converter",
            "area-converter",
            "volume-converter",
            "speed-converter",
            "bytes-converter",
            "temperature-converter",
            "unit-converter",
            "px-to-rem",
            "viewport-calculator",
            "number-base-converter",
            "weighted-average",
            "factorial-calculator",
            "date-difference",
            "working-days",
            "week-number",
            "duration-calculator",
            "base64-decode",
            "hex-decoder",
            "json-unescape",
            "json-unflatten",
            "jwt-decoder",
            "jwt-generator",
            "jwt-inspect",
            "decrypt-text",
            "query-string-parser",
            "query-string-builder",
            "csv-delimiter-converter",
            "csv-split-column",
            "csv-merge-columns",
            "github-url-parser",
            "color-tools",
        ] {
            assert!(!supports_reuse(tool(id), &Parameters::new()), "{id}");
        }
        for mode in ["Seconds to UTC", "UTC to seconds"] {
            let parameters = Parameters::from([("mode".into(), mode.into())]);
            assert!(!supports_reuse(tool("unix-timestamp"), &parameters));
        }
        for id in [
            "ascii-converter",
            "binary-converter",
            "octal-converter",
            "unicode-converter",
            "morse-code",
        ] {
            for direction in ["Encode", "Decode"] {
                let parameters = Parameters::from([("direction".into(), direction.into())]);
                assert!(!supports_reuse(tool(id), &parameters), "{id}: {direction}");
            }
        }
    }

    #[test]
    fn new_tools_and_tools_without_input_have_no_implicit_capability() {
        let unknown = Tool {
            id: "future-text-transform",
            ..*tool("uppercase")
        };
        assert!(!supports_reuse(&unknown, &Parameters::new()));
        let no_input = Tool {
            input_label: "",
            ..*tool("uppercase")
        };
        assert!(!supports_reuse(&no_input, &Parameters::new()));
    }
}
